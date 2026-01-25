//! Benchmark tests for performance analysis
//!
//! These tests measure and validate the performance characteristics
//! of the file indexer under various conditions.

use file_indexer::indexer::Indexer;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use tempfile::TempDir;

/// Benchmark configuration
struct BenchmarkConfig {
    /// Number of files to create
    file_count: usize,
    /// Size of each file in bytes
    file_size: usize,
    /// Directory nesting depth
    depth: usize,
    /// Files per directory
    files_per_dir: usize,
}

impl BenchmarkConfig {
    /// Create a small benchmark (100 files, 1KB each)
    fn small() -> Self {
        Self {
            file_count: 100,
            file_size: 1024,
            depth: 1,
            files_per_dir: 100,
        }
    }

    /// Create a medium benchmark (1000 files, 10KB each)
    fn medium() -> Self {
        Self {
            file_count: 1000,
            file_size: 10 * 1024,
            depth: 2,
            files_per_dir: 50,
        }
    }

    /// Create a large benchmark (10000 files, 1KB each)
    fn large() -> Self {
        Self {
            file_count: 10000,
            file_size: 1024,
            depth: 3,
            files_per_dir: 100,
        }
    }
}

/// Create test directory structure based on configuration
fn create_test_structure(config: &BenchmarkConfig) -> (TempDir, Vec<PathBuf>) {
    let temp_dir = TempDir::new().unwrap();
    let mut created_files = Vec::new();
    let content = vec![0u8; config.file_size];

    for i in 0..config.file_count {
        let dir_depth = (i / config.files_per_dir) % config.depth;
        let dir_path = temp_dir.path().join(format!("level_{}", dir_depth));
        fs::create_dir_all(&dir_path).unwrap();

        let file_path = dir_path.join(format!("file_{:04}.txt", i));
        fs::write(&file_path, &content).unwrap();
        created_files.push(file_path);
    }

    (temp_dir, created_files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_small_sequential() {
        let config = BenchmarkConfig::small();
        let (temp_dir, _files) = create_test_structure(&config);

        let start = Instant::now();
        let indexer = Indexer::new();
        let result = indexer.index(temp_dir.path());
        let duration = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Small sequential benchmark: {} files in {:?} ({:.2} files/sec)",
            config.file_count,
            duration,
            config.file_count as f64 / duration.as_secs_f64()
        );

        // Should complete within reasonable time for small dataset
        assert!(
            duration.as_millis() < 1000,
            "Small benchmark took too long: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_small_parallel() {
        let config = BenchmarkConfig::small();
        let (temp_dir, _files) = create_test_structure(&config);

        let start = Instant::now();
        let indexer = Indexer::new();
        let result = indexer.index_parallel(temp_dir.path());
        let duration = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Small parallel benchmark: {} files in {:?} ({:.2} files/sec)",
            config.file_count,
            duration,
            config.file_count as f64 / duration.as_secs_f64()
        );

        // Should complete within reasonable time for small dataset
        assert!(
            duration.as_millis() < 1000,
            "Small parallel benchmark took too long: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_medium_sequential() {
        let config = BenchmarkConfig::medium();
        let (temp_dir, _files) = create_test_structure(&config);

        let start = Instant::now();
        let indexer = Indexer::new();
        let result = indexer.index(temp_dir.path());
        let duration = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Medium sequential benchmark: {} files in {:?} ({:.2} files/sec)",
            config.file_count,
            duration,
            config.file_count as f64 / duration.as_secs_f64()
        );

        // Should complete within reasonable time for medium dataset
        assert!(
            duration.as_secs() < 10,
            "Medium benchmark took too long: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_medium_parallel() {
        let config = BenchmarkConfig::medium();
        let (temp_dir, _files) = create_test_structure(&config);

        let start = Instant::now();
        let indexer = Indexer::new();
        let result = indexer.index_parallel(temp_dir.path());
        let duration = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Medium parallel benchmark: {} files in {:?} ({:.2} files/sec)",
            config.file_count,
            duration,
            config.file_count as f64 / duration.as_secs_f64()
        );

        // Should complete within reasonable time for medium dataset
        assert!(
            duration.as_secs() < 10,
            "Medium parallel benchmark took too long: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_large_parallel() {
        let config = BenchmarkConfig::large();
        let (temp_dir, _files) = create_test_structure(&config);

        let start = Instant::now();
        let indexer = Indexer::new();
        let result = indexer.index_parallel(temp_dir.path());
        let duration = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Large parallel benchmark: {} files in {:?} ({:.2} files/sec)",
            config.file_count,
            duration,
            config.file_count as f64 / duration.as_secs_f64()
        );

        // Should complete within reasonable time for large dataset
        assert!(
            duration.as_secs() < 30,
            "Large benchmark took too long: {:?}",
            duration
        );
    }

    #[test]
    fn benchmark_memory_usage() {
        let config = BenchmarkConfig::medium();
        let (temp_dir, _files) = create_test_structure(&config);

        // Measure memory usage before and after indexing
        let memory_before = get_memory_usage();

        let indexer = Indexer::new();
        let result = indexer.index_parallel(temp_dir.path());

        let memory_after = get_memory_usage();
        let memory_increase = memory_after.saturating_sub(memory_before);

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count);

        println!(
            "Memory usage: {} KB increase for {} files ({:.2} KB per file)",
            memory_increase / 1024,
            config.file_count,
            memory_increase as f64 / config.file_count as f64 / 1024.0
        );

        // Memory increase should be reasonable (less than 10MB per 1000 files)
        assert!(
            memory_increase < 10 * 1024 * 1024,
            "Memory usage too high: {} KB",
            memory_increase / 1024
        );
    }

    #[test]
    fn benchmark_sequential_vs_parallel() {
        let config = BenchmarkConfig::medium();
        let (temp_dir, _files) = create_test_structure(&config);

        // Sequential benchmark
        let start_seq = Instant::now();
        let indexer = Indexer::new();
        let seq_result = indexer.index(temp_dir.path());
        let seq_duration = start_seq.elapsed();

        // Parallel benchmark
        let start_par = Instant::now();
        let par_result = indexer.index_parallel(temp_dir.path());
        let par_duration = start_par.elapsed();

        assert!(seq_result.is_ok());
        assert!(par_result.is_ok());

        let seq_entries = seq_result.unwrap();
        let par_entries = par_result.unwrap();

        assert_eq!(seq_entries.len(), config.file_count);
        assert_eq!(par_entries.len(), config.file_count);

        let speedup = seq_duration.as_secs_f64() / par_duration.as_secs_f64();

        println!(
            "Sequential vs Parallel: seq={:?}, par={:?}, speedup={:.2}x",
            seq_duration, par_duration, speedup
        );

        // Parallel should generally be faster, but don't enforce strict requirement
        // as it depends on system and file count
        println!("Parallel processing speedup: {:.2}x", speedup);
    }

    #[test]
    fn benchmark_with_hidden_files() {
        let config = BenchmarkConfig::small();
        let (temp_dir, _files) = create_test_structure(&config);

        // Add hidden files
        for i in 0..10 {
            let hidden_path = temp_dir.path().join(format!(".hidden_{}.txt", i));
            fs::write(&hidden_path, "hidden content").unwrap();
        }

        // Benchmark with hidden files excluded
        let start = Instant::now();
        let indexer = Indexer::new(); // hidden=false
        let _result = indexer.index_parallel(temp_dir.path());
        let duration_no_hidden = start.elapsed();

        // Benchmark with hidden files included
        let start = Instant::now();
        let indexer = Indexer::new().with_hidden(true);
        let result = indexer.index_parallel(temp_dir.path());
        let duration_with_hidden = start.elapsed();

        assert!(result.is_ok());
        let entries = result.unwrap();
        assert_eq!(entries.len(), config.file_count + 10); // includes hidden files

        println!(
            "Hidden files impact: without={:?}, with={:?}",
            duration_no_hidden, duration_with_hidden
        );
    }
}

/// Get current memory usage in bytes
/// Note: This is a simplified implementation
fn get_memory_usage() -> usize {
    #[cfg(unix)]
    {
        use std::fs;
        let status = fs::read_to_string("/proc/self/status").unwrap();
        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return parts[1].parse::<usize>().unwrap_or(0) * 1024; // Convert KB to bytes
                }
            }
        }
    }
    0 // Fallback for non-Unix systems
}
