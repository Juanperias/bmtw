use std::io;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BmtwError {
    #[error("HOME environment variable is not set")]
    MissingHome,

    #[error("failed to read/write config file {0}")]
    IoError(#[from] io::Error),

    #[error("failed to parse config file {0}")]
    ParseConfig(#[from] toml::de::Error),

    #[error("invalid battery name: {0}")]
    InvalidBattery(String),

    #[error("max_charge must be between 1 and 100, got {0}")]
    InvalidMaxCharge(u8),

    #[error("failed to write threshold to {path}: {source}")]
    WriteThreshold { path: PathBuf, source: io::Error },
}
