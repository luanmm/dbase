pub mod config;
pub mod db;
pub mod parser;
pub mod poller;
pub mod processor;

pub use config::RfbConfig;
pub use poller::{ArchiveFile, PollerEvent, UpdateCycle, WebDavPoller, create_poller};
pub use processor::Processor;

use async_trait::async_trait;
use dbase_scheduler::{Task, TaskContext};
use dbase_shared::Result;
use tracing::{error, info, warn};
use url::Url;

pub struct RfbSyncTask {
    config: RfbConfig,
    companies_db_path: String,
    tracker_db_path: String,
}

impl RfbSyncTask {
    pub fn new(config: RfbConfig, companies_db_path: &str, tracker_db_path: &str) -> Self {
        Self {
            config,
            companies_db_path: companies_db_path.to_string(),
            tracker_db_path: tracker_db_path.to_string(),
        }
    }

    pub async fn run_standalone(&self) -> Result<()> {
        info!("Starting RFB sync task (standalone mode)");

        let parsed_uri = Url::parse(&self.config.uri)
            .map_err(|e| dbase_shared::Error::Config(format!("Failed to parse URI: {}", e)))?;

        let base_path = parsed_uri.path();

        let poller = WebDavPoller::new(self.config.clone())
            .map_err(|e| dbase_shared::Error::Api(format!("Failed to create poller: {}", e)))?;

        let mut cycles = poller.list_cycles().await?;
        info!("Found {} cycles on server", cycles.len());

        cycles.sort_by(|a, b| b.id.cmp(&a.id));

        let target_cycle = cycles.first();
        if let Some(cycle) = target_cycle {
            info!("Found target cycle: {} at path {}", cycle.id, cycle.path);

            let processor = Processor::new(&self.companies_db_path, &self.tracker_db_path)?;

            let files = poller.list_cycle_files(&cycle.id).await?;
            info!("Found {} files in cycle {}", files.len(), cycle.id);

            for file in files {
                info!(
                    "Processing file: {} ({} bytes)",
                    file.filename, file.size_bytes
                );

                let file_path = format!(
                    "{}/{}/{}",
                    base_path.trim_matches('/'),
                    cycle.path.trim_matches('/'),
                    file.filename
                );

                let mut uri_parts = parsed_uri.clone();
                uri_parts.set_path(&file_path);

                let file_uri = uri_parts.to_string();
                info!("Full URI for runarchive: {}", file_uri);

                let result = processor
                    .process_zip_to_db(&file_uri, &file.filename, &cycle.id)
                    .await;
                if let Err(e) = result {
                    error!("Failed to process file {}: {}", file.filename, e);
                }
            }

            processor.finish()?;
        } else {
            warn!("Nothing found on server.");
        }

        info!("RFB sync task completed");
        Ok(())
    }
}

#[async_trait]
impl Task for RfbSyncTask {
    fn name(&self) -> &str {
        "rfb_sync"
    }

    fn schedule(&self) -> &str {
        "0 0 1 * *"
    }

    async fn run(&self, _ctx: &TaskContext) -> Result<()> {
        self.run_standalone().await
    }
}
