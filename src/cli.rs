//! Command-line interface for the file indexer
//!
//! This module defines the CLI structure and argument parsing using clap.

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Command-line arguments for the file indexer
///
/// This struct defines all the command-line options and their documentation.
#[derive(Parser, Debug)]
#[command(name = "file_indexer")]
#[command(about = "A fast file indexing utility")]
#[command(version)]
pub struct Cli {
    /// Directory to index (defaults to current directory)
    #[arg(help = "Directory to index")]
    pub path: Option<PathBuf>,

    /// Include hidden files in the index
    #[arg(short = 'a', long = "all", help = "Include hidden files")]
    pub hidden: bool,

    /// Maximum directory traversal depth
    #[arg(short, long, help = "Maximum traversal depth")]
    pub max_depth: Option<usize>,

    /// Output format for the results
    #[arg(short, long, default_value = "text", help = "Output format")]
    pub format: OutputFormat,

    /// Follow symbolic links during traversal
    #[arg(short = 'L', long, help = "Follow symbolic links")]
    pub follow_symlinks: bool,

    /// Use parallel processing for better performance
    #[arg(short, long, help = "Use parallel processing")]
    pub parallel: bool,
}
/// Available output formats for the indexer results
#[derive(ValueEnum, Debug, Clone)]
pub enum OutputFormat {
    /// Human-readable text format
    Text,
    /// Machine-readable JSON format
    Json,
}
