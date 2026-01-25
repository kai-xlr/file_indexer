//! Unit tests for the file indexer models

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

use crate::models::FileEntry;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_entry_creation() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "Hello, World!").unwrap();

        let entry = FileEntry::new(file_path).unwrap();

        assert_eq!(entry.filename(), Some("test.txt"));
        assert_eq!(entry.extension(), Some("txt"));
        assert!(!entry.is_empty());
        assert!(!entry.is_hidden);
        assert!(entry.modified.is_some());
        assert_eq!(entry.size, 13);
    }

    #[test]
    fn test_hidden_file_detection() {
        let temp_dir = TempDir::new().unwrap();
        let hidden_path = temp_dir.path().join(".hidden");
        fs::write(&hidden_path, "secret").unwrap();

        let entry = FileEntry::new(hidden_path).unwrap();
        assert!(entry.is_hidden);
    }

    #[test]
    fn test_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let empty_path = temp_dir.path().join("empty.txt");
        fs::write(&empty_path, "").unwrap();

        let entry = FileEntry::new(empty_path).unwrap();
        assert!(entry.is_empty());
        assert_eq!(entry.size, 0);
    }

    #[test]
    fn test_extension_handling() {
        let temp_dir = TempDir::new().unwrap();

        // Test file with extension
        let file_with_ext = temp_dir.path().join("test.rs");
        fs::write(&file_with_ext, "fn main() {}").unwrap();
        let entry = FileEntry::new(file_with_ext).unwrap();
        assert_eq!(entry.extension(), Some("rs"));

        // Test file without extension
        let file_no_ext = temp_dir.path().join("README");
        fs::write(&file_no_ext, "# README").unwrap();
        let entry = FileEntry::new(file_no_ext).unwrap();
        assert_eq!(entry.extension(), None);
    }

    #[test]
    fn test_filename_extraction() {
        let temp_dir = TempDir::new().unwrap();
        let complex_path = temp_dir
            .path()
            .join("nested")
            .join("deep")
            .join("complex_file.test.txt");
        fs::create_dir_all(complex_path.parent().unwrap()).unwrap();
        fs::write(&complex_path, "content").unwrap();

        let entry = FileEntry::new(complex_path).unwrap();
        assert_eq!(entry.filename(), Some("complex_file.test.txt"));
    }

    #[test]
    fn test_display_implementation() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("display_test.txt");
        fs::write(&file_path, "test content").unwrap();

        let entry = FileEntry::new(file_path).unwrap();
        let display_str = format!("{}", entry);
        assert!(display_str.contains("display_test.txt"));
        assert!(display_str.contains("12 bytes")); // "test content" length
    }

    #[test]
    fn test_nonexistent_file() {
        let nonexistent = PathBuf::from("/nonexistent/path/file.txt");
        let result = FileEntry::new(nonexistent);
        assert!(result.is_err());
    }
}
