use std::fmt;

#[derive(Debug, Clone)]
pub enum Error {
    Config(String),
    Db(String),
    Io(String),
    Parse(String),
    Task(String),
    Api(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Config(s) => write!(f, "Config error: {}", s),
            Error::Db(s) => write!(f, "Database error: {}", s),
            Error::Io(s) => write!(f, "IO error: {}", s),
            Error::Parse(s) => write!(f, "Parse error: {}", s),
            Error::Task(s) => write!(f, "Task error: {}", s),
            Error::Api(s) => write!(f, "API error: {}", s),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Parse(e.to_string())
    }
}

impl From<toml::de::Error> for Error {
    fn from(e: toml::de::Error) -> Self {
        Error::Config(e.to_string())
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
