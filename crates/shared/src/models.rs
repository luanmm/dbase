use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum CompanySize {
    #[serde(rename = "00")]
    NotInformed = 0,
    #[serde(rename = "01")]
    Micro = 1,
    #[serde(rename = "03")]
    Small = 3,
    #[serde(rename = "05")]
    Others = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum StakeholderType {
    #[serde(rename = "1")]
    Legal = 1,
    #[serde(rename = "2")]
    Physical = 2,
    #[serde(rename = "3")]
    Foreign = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCycleStatus {
    Pending,
    Processing,
    Processed,
    Skipped,
}

impl UpdateCycleStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::Processed => "processed",
            Self::Skipped => "skipped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFileStatus {
    Pending,
    Processing,
    Processed,
}

impl ArchiveFileStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Processing => "processing",
            Self::Processed => "processed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCycle {
    pub cycle_id: String,
    pub status: String,
    pub checked_at: Option<String>,
    pub swap_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveFile {
    pub id: Option<i64>,
    pub cycle_id: String,
    pub filename: String,
    pub file_type: String,
    pub file_index: Option<i64>,
    pub size_bytes: Option<i64>,
    pub status: String,
    pub processed_at: Option<String>,
}

pub fn parse_zip_filename(filename: &str) -> (String, Option<i64>) {
    let base = filename.strip_suffix(".zip").unwrap_or(filename);
    let mut split_pos = base.len();
    for (i, ch) in base.char_indices().rev() {
        if ch.is_ascii_digit() {
            split_pos = i;
        } else {
            break;
        }
    }
    if split_pos < base.len() && split_pos > 0 {
        let file_type = base[..split_pos].to_string();
        let file_index = base[split_pos..].parse::<i64>().ok();
        (file_type, file_index)
    } else {
        (base.to_string(), None)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}
