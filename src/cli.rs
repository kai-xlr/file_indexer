use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "file_indexer")]
#[command(about = "A fast file indexing utility")]
pub struct Cli {
    #[arg(help = "Directory to index")]
    pub path: Option<PathBuf>,

    #[arg(short = 'a', long = "all", help = "Include hidden files")]
    pub hidden: bool,

    #[arg(short, long, help = "Maximum traversal depth")]
    pub max_depth: Option<usize>,

    #[arg(short, long, default_value = "text", help = "Output format")]
    pub format: OutputFormat,

    #[arg(short = 'L', long, help = "Follow symbolic links")]
    pub follow_symlinks: bool,

    #[arg(short, long, help = "Use parallel processing")]
    pub parallel: bool,
}
#[derive(ValueEnum, Debug, Clone)]
pub enum OutputFormat {
    Text,
    Json,
}
