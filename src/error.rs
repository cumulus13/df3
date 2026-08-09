//! Error types for df3.

use std::path::PathBuf;
use thiserror::Error;

/// Result alias used throughout df3.
pub type Result<T> = std::result::Result<T, Df3Error>;

/// All errors that df3 can produce.
#[derive(Debug, Error)]
pub enum Df3Error {
    #[error("failed to read mount table: {0}")]
    MountTable(String),

    #[error("failed to stat filesystem at {path}: {source}")]
    StatFs {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("path not found or not mounted: {0}")]
    PathNotFound(PathBuf),

    #[error("invalid hex color '{0}' (expected format #RRGGBB or RRGGBB)")]
    InvalidHexColor(String),

    #[error("invalid threshold spec '{0}' (expected PERCENT=#RRGGBB, e.g. 90=#FF0000)")]
    InvalidThresholdSpec(String),

    #[error("invalid block size '{0}'")]
    InvalidBlockSize(String),

    #[error("invalid config file: {0}")]
    Config(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Csv(#[from] csv::Error),

    #[error("platform not supported for disk enumeration")]
    UnsupportedPlatform,
}
