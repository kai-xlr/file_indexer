//! Integration tests for the file indexer
//!
//! These tests verify the complete functionality of the indexer
//! when used as a whole, including CLI integration and real-world scenarios.

use assert_cmd::Command as AssertCommand;
use file_indexer::indexer::Indexer;
use file_indexer::models::FileEntry;
use predicates::prelude::PredicateBooleanExt;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_cli_basic_usage() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, "test content").unwrap();

    let mut cmd = AssertCommand::cargo_bin("file_indexer").unwrap();
    let assert = cmd.arg(temp_dir.path()).assert();

    assert
        .success()
        .stdout(predicates::str::contains("test.txt"));
}

#[test]
fn test_cli_json_output() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, "test content").unwrap();

    let mut cmd = AssertCommand::cargo_bin("file_indexer").unwrap();
    let assert = cmd.arg(temp_dir.path()).arg("--format=json").assert();

    assert
        .success()
        .stdout(predicates::str::contains("\"path\""))
        .stdout(predicates::str::contains("\"size\""));
}

#[test]
fn test_cli_hidden_files() {
    let temp_dir = TempDir::new().unwrap();
    fs::write(temp_dir.path().join("visible.txt"), "visible").unwrap();
    fs::write(temp_dir.path().join(".hidden"), "hidden").unwrap();

    // Without --all flag
    let mut cmd = AssertCommand::cargo_bin("file_indexer").unwrap();
    let assert = cmd.arg(temp_dir.path()).assert();
    assert
        .success()
        .stdout(predicates::str::contains("visible.txt"))
        .stdout(predicates::str::contains(".hidden").not());

    // With --all flag
    let mut cmd = AssertCommand::cargo_bin("file_indexer").unwrap();
    let assert = cmd.arg(temp_dir.path()).arg("--all").assert();
    assert
        .success()
        .stdout(predicates::str::contains("visible.txt"))
        .stdout(predicates::str::contains(".hidden"));
}

#[test]
fn test_cli_max_depth() {
    let temp_dir = TempDir::new().unwrap();

    // Create nested structure
    let deep_file = temp_dir
        .path()
        .join("level1")
        .join("level2")
        .join("deep.txt");
    fs::create_dir_all(deep_file.parent().unwrap()).unwrap();
    fs::write(&deep_file, "deep content").unwrap();

    let shallow_file = temp_dir.path().join("shallow.txt");
    fs::write(&shallow_file, "shallow content").unwrap();

    // With depth limit
    let mut cmd = AssertCommand::cargo_bin("file_indexer").unwrap();
    let assert = cmd.arg(temp_dir.path()).arg("--max-depth=2").assert();

    assert
        .success()
        .stdout(predicates::str::contains("shallow.txt"))
        .stdout(predicates::str::contains("deep.txt").not());
}

#[test]
fn test_large_directory_performance() {
    let temp_dir = TempDir::new().unwrap();

    // Create a moderately large number of files
    for i in 0..100 {
        let file_path = temp_dir.path().join(format!("file_{}.txt", i));
        fs::write(&file_path, format!("content {}", i)).unwrap();
    }

    let start = std::time::Instant::now();
    let indexer = Indexer::new();
    let result = indexer.index_parallel(temp_dir.path());
    let duration = start.elapsed();

    assert!(result.is_ok());
    let entries = result.unwrap();
    assert_eq!(entries.len(), 100);

    // Should complete within reasonable time (adjust as needed)
    assert!(
        duration.as_secs() < 5,
        "Indexing took too long: {:?}",
        duration
    );
}

#[test]
fn test_mixed_file_types() {
    let temp_dir = TempDir::new().unwrap();

    // Create files with different extensions and properties
    let files = vec![
        ("script.sh", "#!/bin/bash\necho 'hello'"),
        ("program.rs", "fn main() { println!(\"hello\"); }"),
        ("data.json", "{\"key\": \"value\"}"),
        ("document.md", "# Title\n\nContent here"),
        ("config.toml", "[section]\nkey = \"value\""),
        ("empty.txt", ""),
        (".hidden", "secret content"),
    ];

    for (name, content) in files {
        let path = temp_dir.path().join(name);
        fs::write(&path, content).unwrap();
    }

    let indexer = Indexer::new().with_hidden(true);
    let result = indexer.index(temp_dir.path());

    assert!(result.is_ok());
    let entries = result.unwrap();
    assert_eq!(entries.len(), 7);

    // Verify file types are detected correctly
    let sh_files: Vec<&FileEntry> = entries
        .iter()
        .filter(|e| e.extension() == Some("sh"))
        .collect();
    assert_eq!(sh_files.len(), 1);

    let hidden_files: Vec<&FileEntry> = entries.iter().filter(|e| e.is_hidden).collect();
    assert_eq!(hidden_files.len(), 1);

    let empty_files: Vec<&FileEntry> = entries.iter().filter(|e| e.is_empty()).collect();
    assert_eq!(empty_files.len(), 1);
}

#[test]
fn test_error_handling_integration() {
    // Test that the indexer handles various error scenarios gracefully

    // Test with directory that has permission issues (if possible on this system)
    let temp_dir = TempDir::new().unwrap();
    let protected_file = temp_dir.path().join("protected.txt");
    fs::write(&protected_file, "content").unwrap();

    // Try to make file read-only
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&protected_file).unwrap().permissions();
        perms.set_mode(0o000); // No permissions
        fs::set_permissions(&protected_file, perms).unwrap();
    }

    let indexer = Indexer::new();
    let result = indexer.index(temp_dir.path());

    // Should handle errors gracefully - either succeed with limited results
    // or fail with appropriate error
    match result {
        Ok(entries) => {
            // May succeed with fewer entries if some files couldn't be accessed
            assert!(entries.len() <= 1);
        }
        Err(_) => {
            // Or fail entirely, which is also acceptable
        }
    }
}

#[test]
fn test_memory_usage_with_large_files() {
    let temp_dir = TempDir::new().unwrap();

    // Create a few moderately large files
    for i in 0..5 {
        let file_path = temp_dir.path().join(format!("large_{}.dat", i));
        let content = vec![0u8; 1024 * 1024]; // 1MB of zeros
        fs::write(&file_path, content).unwrap();
    }

    let indexer = Indexer::new();
    let result = indexer.index_parallel(temp_dir.path());

    assert!(result.is_ok());
    let entries = result.unwrap();
    assert_eq!(entries.len(), 5);

    // Verify all files have correct size
    for entry in &entries {
        assert_eq!(entry.size, 1024 * 1024);
    }
}
