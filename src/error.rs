use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IndexerError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Path does not exist: {0}")]
    PathNotFound(PathBuf),

    #[error("Cannot access directory: {0}")]
    DirectoryAccess(PathBuf),
}

pub type Result<T> = std::result::Result<T, IndexerError>;
