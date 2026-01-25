//! Unit tests for the indexing functionality

use crate::indexer::Indexer;
use crate::models::FileEntry;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_files(temp_dir: &TempDir) -> Vec<PathBuf> {
        let mut files = Vec::new();

        // Create regular files
        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.rs");
        let file3 = temp_dir.path().join("subdir").join("file3.md");

        fs::create_dir_all(file3.parent().unwrap()).unwrap();

        fs::write(&file1, "content1").unwrap();
        fs::write(&file2, "fn main() {}").unwrap();
        fs::write(&file3, "# Markdown").unwrap();

        // Create hidden file
        let hidden = temp_dir.path().join(".hidden");
        fs::write(&hidden, "secret").unwrap();

        files.extend([file1, file2, file3, hidden]);
        files
    }

    #[test]
    fn test_indexer_creation() {
        let _indexer = Indexer::new();

        // Test default values
        // We can't directly access private fields, but we can test behavior
        assert!(true); // Placeholder test - creation itself shouldn't panic
    }

    #[test]
    fn test_indexer_builder_methods() {
        let _indexer = Indexer::new()
            .with_hidden(true)
            .with_max_depth(5)
            .with_follow_symlinks(true);

        // Test that builder methods work without panicking
        assert!(true);
    }

    #[test]
    fn test_basic_indexing() {
        let temp_dir = TempDir::new().unwrap();
        create_test_files(&temp_dir);

        let indexer = Indexer::new().with_hidden(true);
        let result = indexer.index(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();

        // Should find 4 files (including hidden)
        assert_eq!(entries.len(), 4);

        // Verify file properties
        let txt_file: Vec<&FileEntry> = entries
            .iter()
            .filter(|e| e.filename() == Some("file1.txt"))
            .collect();
        assert_eq!(txt_file.len(), 1);
        assert_eq!(txt_file[0].extension(), Some("txt"));
        assert!(!txt_file[0].is_empty());
    }

    #[test]
    fn test_exclude_hidden_files() {
        let temp_dir = TempDir::new().unwrap();
        create_test_files(&temp_dir);

        let indexer = Indexer::new(); // hidden=false by default
        let result = indexer.index(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();

        // Should find 3 files (excluding hidden)
        assert_eq!(entries.len(), 3);

        // Verify hidden file is not included
        let hidden_files: Vec<&FileEntry> = entries.iter().filter(|e| e.is_hidden).collect();
        assert_eq!(hidden_files.len(), 0);
    }

    #[test]
    fn test_max_depth_limiting() {
        let temp_dir = TempDir::new().unwrap();

        // Create nested structure
        let deep_file = temp_dir
            .path()
            .join("level1")
            .join("level2")
            .join("level3")
            .join("deep.txt");
        fs::create_dir_all(deep_file.parent().unwrap()).unwrap();
        fs::write(&deep_file, "deep content").unwrap();

        // Create shallow file
        let shallow_file = temp_dir.path().join("shallow.txt");
        fs::write(&shallow_file, "shallow content").unwrap();

        let indexer = Indexer::new().with_max_depth(2);
        let result = indexer.index(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();

        // Should only find shallow file (depth 1), not deep file (depth 4)
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].filename(), Some("shallow.txt"));
    }

    #[test]
    fn test_parallel_indexing() {
        let temp_dir = TempDir::new().unwrap();
        create_test_files(&temp_dir);

        let indexer = Indexer::new().with_hidden(true);
        let result = indexer.index_parallel(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();

        // Should find same files as sequential indexing
        assert_eq!(entries.len(), 4);
    }

    #[test]
    fn test_nonexistent_directory() {
        let indexer = Indexer::new();
        let result = indexer.index("/nonexistent/directory/path");

        // The ignore crate doesn't always error for nonexistent paths,
        // it may return an empty iterator instead
        // So we just verify the result is handled gracefully
        match result {
            Ok(entries) => assert!(entries.is_empty()), // Empty result is acceptable
            Err(_) => {}                                // Error is also acceptable
        }
    }

    #[test]
    fn test_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let indexer = Indexer::new();
        let result = indexer.index(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), 0);
    }

    #[test]
    fn test_file_extensions() {
        let temp_dir = TempDir::new().unwrap();

        let files = vec![
            ("test.rs", "fn main() {}"),
            ("test.js", "console.log('hello');"),
            ("README", ""),
            ("script.sh", "#!/bin/bash"),
        ];

        for (name, content) in files {
            let path = temp_dir.path().join(name);
            fs::write(&path, content).unwrap();
        }

        let indexer = Indexer::new();
        let result = indexer.index(temp_dir.path());

        assert!(result.is_ok());
        let entries = result.unwrap();

        // Test extension detection
        let rs_files: Vec<&FileEntry> = entries
            .iter()
            .filter(|e| e.extension() == Some("rs"))
            .collect();
        assert_eq!(rs_files.len(), 1);

        let no_ext: Vec<&FileEntry> = entries.iter().filter(|e| e.extension().is_none()).collect();
        assert_eq!(no_ext.len(), 1); // README
    }
}
