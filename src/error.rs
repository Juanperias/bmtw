use std::io;
use std::num::ParseIntError;
use std::path::PathBuf;
use std::str::Utf8Error;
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

    #[error("empty battery property")]
    EmptyProperty,

    #[error("no default battery found")]
    NoDefaultBatteryFound,

    #[error("max_charge must be between 1 and 100, got {0}")]
    InvalidMaxCharge(u8),

    #[error("invalid action in {0}")]
    InvalidAction(PathBuf),

    #[error("Utf8 Error: {0}")]
    Utf8Error(#[from] Utf8Error),

    #[error("Parse Int Error: {0}")]
    ParseIntError(#[from] ParseIntError),
}
