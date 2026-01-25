//! Unit tests for the error handling module

use crate::error::{IndexerError, Result};
use std::io;
use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_io_conversion() {
        let io_error = io::Error::new(io::ErrorKind::NotFound, "File not found");
        let indexer_error: IndexerError = io_error.into();

        assert!(matches!(indexer_error, IndexerError::Io(_)));
        let display_str = format!("{}", indexer_error);
        assert!(display_str.contains("Failed to access file system"));
        assert!(display_str.contains("File not found"));
    }

    #[test]
    fn test_index_error_creation() {
        let error = IndexerError::index_error("Custom error message", None);

        match error {
            IndexerError::IndexError(msg) => {
                assert_eq!(msg, "Custom error message");
            }
            _ => panic!("Expected IndexError"),
        }
    }

    #[test]
    fn test_index_error_with_path() {
        let path = Path::new("/test/path");
        let error = IndexerError::index_error("Path error", Some(path));

        match error {
            IndexerError::IndexError(msg) => {
                assert!(msg.contains("Path error"));
                assert!(msg.contains("/test/path"));
            }
            _ => panic!("Expected IndexError"),
        }
    }

    #[test]
    fn test_error_display() {
        let errors = vec![
            IndexerError::IndexError("Test message".to_string()),
            IndexerError::index_error("Context message", Some(Path::new("/test"))),
        ];

        for error in errors {
            let display = format!("{}", error);
            assert!(!display.is_empty());
            assert!(display.len() > 10); // Reasonable minimum length
        }
    }

    #[test]
    fn test_error_debug() {
        let error = IndexerError::IndexError("Debug test".to_string());
        let debug_str = format!("{:?}", error);

        assert!(debug_str.contains("IndexError"));
        assert!(debug_str.contains("Debug test"));
    }

    #[test]
    fn test_result_type_alias() {
        let successful_result: Result<String> = Ok("success".to_string());
        let error_result: Result<String> = Err(IndexerError::IndexError("failed".to_string()));

        assert!(successful_result.is_ok());
        assert!(error_result.is_err());
    }
}
