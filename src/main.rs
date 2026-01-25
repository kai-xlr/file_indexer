use clap::Parser;
use file_indexer::{cli::Cli, error::Result, indexer::Indexer};
use std::path::PathBuf;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let root = cli.path.unwrap_or_else(|| PathBuf::from("."));

    let mut indexer = Indexer::new();
    if cli.hidden {
        indexer = indexer.with_hidden(true);
    }
    if let Some(depth) = cli.max_depth {
        indexer = indexer.with_max_depth(depth);
    }
    if cli.follow_symlinks {
        indexer = indexer.with_follow_symlinks(true);
    }

    let files = if cli.parallel {
        indexer.index_parallel(&root)?
    } else {
        indexer.index(&root)?
    };

    match cli.format {
        file_indexer::cli::OutputFormat::Text => {
            println!("Indexed {} files", files.len());
            for file in files {
                println!("{}", file);
            }
        }
        file_indexer::cli::OutputFormat::Json => {
            println!("{}", serde_json::to_string(&files)?);
        }
    }

    Ok(())
}
