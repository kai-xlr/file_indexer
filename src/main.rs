use file_indexer::error::Result;
use file_indexer::indexer::Indexer;

fn main() -> Result<()> {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let indexer = Indexer::new();
    let files = indexer.index(root)?;

    println!("Indexed {} files", files.len());
    println!("{}", "=".repeat(60));

    for file in files {
        let hidden = if file.is_hidden { " [hidden]" } else { "" };
        let executable = if file.is_executable { " [exec]" } else { "" };
        let modified = file
            .modified
            .map(|t| format!(" (modified: {:?})", t))
            .unwrap_or_default();

        println!("{}{}{}{}", file, hidden, executable, modified);
    }

    Ok(())
}
