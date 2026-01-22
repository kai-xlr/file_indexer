mod error;
mod indexer;
mod models;

use error::Result;
use indexer::index_dir;
use std::path::Path;

fn main() -> Result<()> {
    let root = Path::new(".");
    let index = index_dir(root)?;

    for entry in index {
        println!("{entry:?}");
    }
    Ok(())
}
