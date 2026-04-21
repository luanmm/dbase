use chrono::{DateTime, Utc};
use opendal::Operator;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::rfb::config::RfbConfig;
use crate::rfb::parser::parse_zip_filename;

pub struct WebDavPoller {
    operator: Operator,
    // config: RfbConfig,
    retry_count: usize,
    retry_delay: Duration,
}

#[derive(Debug, Clone)]
pub struct UpdateCycle {
    pub id: String,
    pub path: String,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArchiveFile {
    pub cycle_id: String,
    pub filename: String,
    pub file_type: Option<String>,
    pub file_index: Option<i32>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub enum PollerEvent {
    CycleDiscovered(UpdateCycle),
    FilesDiscovered(Vec<ArchiveFile>),
    Error(String),
}

impl WebDavPoller {
    pub fn new(config: RfbConfig) -> Result<Self, dbase_shared::Error> {
        let operator = Operator::from_uri(config.uri).map_err(|e| {
            dbase_shared::Error::Api(format!("Failed to create WebDAV operator: {}", e))
        })?;

        Ok(Self {
            operator,
            // config,
            retry_count: 3,
            retry_delay: Duration::from_secs(5),
        })
    }

    pub fn with_retry_config(mut self, retry_count: usize, retry_delay_secs: u64) -> Self {
        self.retry_count = retry_count;
        self.retry_delay = Duration::from_secs(retry_delay_secs);
        self
    }

    async fn retry_operation<T, F, Fut>(
        &self,
        operation_name: &str,
        mut operation: F,
    ) -> Result<T, dbase_shared::Error>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T, dbase_shared::Error>>,
    {
        let mut last_error = None;

        for attempt in 0..self.retry_count {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e.clone());
                    if attempt < self.retry_count - 1 {
                        warn!(
                            "{} attempt {} failed: {}. Retrying in {:?}...",
                            operation_name,
                            attempt + 1,
                            e,
                            self.retry_delay
                        );
                        tokio::time::sleep(self.retry_delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            dbase_shared::Error::Api(format!(
                "{} failed after {} attempts",
                operation_name, self.retry_count
            ))
        }))
    }

    pub async fn list_cycles(&self) -> Result<Vec<UpdateCycle>, dbase_shared::Error> {
        self.retry_operation("list_cycles", || async {
            info!("Listing cycles from WebDAV root");

            let mut entries =
                self.operator.list("/").await.map_err(|e| {
                    dbase_shared::Error::Api(format!("Failed to list cycles: {}", e))
                })?;

            let cycles: Vec<UpdateCycle> = entries
                .iter_mut()
                .filter_map(|entry| {
                    let path = entry.path().to_string();
                    if path.ends_with('/') && !path.trim_start_matches('/').is_empty() {
                        let id = path
                            .trim_start_matches('/')
                            .trim_end_matches('/')
                            .to_string();
                        if id.len() == 7 && id.chars().skip(4).next() == Some('-') {
                            return Some(UpdateCycle {
                                id: id.clone(),
                                path: format!("/{}/", id),
                                last_modified: entry.metadata().last_modified().map(|t| {
                                    DateTime::<Utc>::from_timestamp_micros(
                                        t.into_inner().as_microsecond(),
                                    )
                                    .map(|d| d.to_rfc3339())
                                    .expect("Wrong \"last_modified\" date format.")
                                }),
                            });
                        }
                    }
                    None
                })
                .collect();

            info!("Found {} cycles", cycles.len());
            Ok(cycles)
        })
        .await
    }

    pub async fn list_cycle_files(
        &self,
        cycle_id: &str,
    ) -> Result<Vec<ArchiveFile>, dbase_shared::Error> {
        let path = format!("/{}/", cycle_id);

        self.retry_operation("list_cycle_files", || {
            let path = path.clone();
            let cycle_id = cycle_id.to_string();
            async move {
                info!("Listing files in cycle: {}", cycle_id);

                let mut entries = self.operator.list(&path).await.map_err(|e| {
                    dbase_shared::Error::Api(format!("Failed to list files: {}", e))
                })?;

                let files: Vec<ArchiveFile> = entries
                    .iter_mut()
                    .filter_map(|entry| {
                        let name = entry.path().to_string();
                        if name.ends_with(".zip") {
                            let filename = name.split('/').last()?.to_string();
                            let (file_type, file_index) = parse_zip_filename(&filename);
                            return Some(ArchiveFile {
                                cycle_id: cycle_id.clone(),
                                filename: filename.clone(),
                                file_type: Some(file_type.to_string()),
                                file_index: Some(file_index as i32),
                                size_bytes: entry.metadata().content_length(),
                            });
                        }
                        None
                    })
                    .collect();

                info!("Found {} files in cycle {}", files.len(), cycle_id);
                Ok(files)
            }
        })
        .await
    }

    pub async fn download_file(
        &self,
        cycle_id: &str,
        filename: &str,
    ) -> Result<Vec<u8>, dbase_shared::Error> {
        let path = format!("/{}/{}", cycle_id, filename);

        self.retry_operation("download_file", || {
            let path = path.clone();
            async move {
                info!("Downloading file: {}", path);

                let bytes = self.operator.read(&path).await.map_err(|e| {
                    dbase_shared::Error::Api(format!("Failed to download file: {}", e))
                })?;

                info!("Downloaded {} bytes", bytes.len());
                Ok(bytes.to_vec())
            }
        })
        .await
    }

    pub async fn file_exists(
        &self,
        cycle_id: &str,
        filename: &str,
    ) -> Result<bool, dbase_shared::Error> {
        let path = format!("/{}/{}", cycle_id, filename);

        self.retry_operation("file_exists", || {
            let path = path.clone();
            async move {
                match self.operator.stat(&path).await {
                    Ok(_) => Ok(true),
                    Err(e) => {
                        if e.to_string().contains("NotFound") {
                            Ok(false)
                        } else {
                            Err(dbase_shared::Error::Api(format!(
                                "Failed to check file existence: {}",
                                e
                            )))
                        }
                    }
                }
            }
        })
        .await
    }

    pub async fn get_file_metadata(
        &self,
        cycle_id: &str,
        filename: &str,
    ) -> Result<(Option<u64>, Option<String>), dbase_shared::Error> {
        let path = format!("/{}/{}", cycle_id, filename);

        self.retry_operation("get_file_metadata", || {
            let path = path.clone();
            async move {
                let meta = self.operator.stat(&path).await.map_err(|e| {
                    dbase_shared::Error::Api(format!("Failed to get metadata: {}", e))
                })?;

                let size = meta.content_length();
                let modified = meta.last_modified().map(|t| {
                    DateTime::<Utc>::from_timestamp_micros(t.into_inner().as_microsecond())
                        .map(|d| d.to_rfc3339())
                        .expect("Wrong \"last_modified\" date format.")
                });

                Ok((Some(size), modified))
            }
        })
        .await
    }

    pub async fn start_polling(&self, tx: mpsc::Sender<PollerEvent>, poll_interval: Duration) {
        info!("Starting WebDAV polling with interval {:?}", poll_interval);

        loop {
            match self.list_cycles().await {
                Ok(cycles) => {
                    for cycle in cycles {
                        let _ = tx.send(PollerEvent::CycleDiscovered(cycle)).await;
                    }
                }
                Err(e) => {
                    error!("Failed to poll cycles: {}", e);
                    let _ = tx
                        .send(PollerEvent::Error(format!("Poll error: {}", e)))
                        .await;
                }
            }

            tokio::time::sleep(poll_interval).await;
        }
    }
}

pub async fn create_poller(config: &RfbConfig) -> Result<WebDavPoller, dbase_shared::Error> {
    WebDavPoller::new(config.clone())
        .map_err(|e| dbase_shared::Error::Api(format!("Failed to create poller: {}", e)))
}
