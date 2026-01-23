use std::fs;
use std::path::{Path, PathBuf};

struct FileEntry {
    path: PathBuf,
    size: u64,
}

fn index_files<P: AsRef<Path>>(root: P) -> Vec<FileEntry> {
    let mut stack = Vec::new();
    stack.push(root.as_ref().to_path_buf());

    let mut files = Vec::with_capacity(128);

    while let Some(current_path) = stack.pop() {
        let entries = match fs::read_dir(&current_path) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };
            if file_type.is_dir() {
                stack.push(path)
            } else if file_type.is_file() {
                let metadata = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                files.push(FileEntry {
                    path,
                    size: metadata.len(),
                });
            }
        }
    }
    files
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let files = index_files(root);

    println!("Indexed {} files", files.len());
    for file in files {
        println!("{}: {} bytes", file.path.display(), file.size);
    }
}
