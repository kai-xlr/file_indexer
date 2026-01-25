//! Error handling for the file indexer
//!
//! This module defines the error types and result types used
//! throughout the file indexer library.

use thiserror::Error;

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, IndexerError>;

/// Main error type for the file indexer
///
/// This enum encompasses all possible errors that can occur during
/// file indexing operations, providing context and appropriate error
/// chaining for debugging and error handling.
#[derive(Error, Debug)]
pub enum IndexerError {
    /// IO-related errors from file system operations
    ///
    /// These errors occur during file metadata reading, directory access,
    /// or other file system operations. They automatically include the
    /// original IO error for detailed context.
    #[error("Failed to access file system: {0}")]
    Io(#[from] std::io::Error),

    /// Directory traversal errors from the ignore crate
    ///
    /// These errors occur during directory walking when encountering
    /// permission issues, invalid paths, or other traversal problems.
    #[error("Directory traversal failed: {0}")]
    Walk(#[from] ignore::Error),

    /// General indexing errors with custom messages
    ///
    /// Used for application-specific errors that don't fit into other categories.
    /// Provides a descriptive message for the specific failure.
    #[error("Indexing operation failed: {0}")]
    IndexError(String),

    /// JSON serialization/deserialization errors
    ///
    /// These errors occur when converting file entries to or from JSON format,
    /// commonly used for output or configuration operations.
    #[error("JSON processing error: {0}")]
    Serde(#[from] serde_json::Error),
}

impl IndexerError {
    /// Creates a new IndexError with additional context
    ///
    /// # Arguments
    ///
    /// * `message` - The error message
    /// * `path` - Optional path where the error occurred
    ///
    /// # Returns
    ///
    /// Returns a new IndexError instance
    ///
    /// # Example
    ///
    /// ```rust
    /// use file_indexer::error::IndexerError;
    /// use std::path::Path;
    ///
    /// let error = IndexerError::index_error("Permission denied", Some(Path::new("/secret/file")));
    /// ```
    pub fn index_error<S: Into<String>>(message: S, path: Option<&std::path::Path>) -> Self {
        let message = match path {
            Some(p) => format!("{} (at: {})", message.into(), p.display()),
            None => message.into(),
        };
        Self::IndexError(message)
    }
}

#[cfg(test)]
mod tests;
