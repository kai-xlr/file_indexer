use crate::error::{IndexerError, Result};
use crate::models::FileEntry;
use std::fs;
use std::path::Path;

pub fn index_dir(path: &Path) -> Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    let mut dirs_to_visit = Vec::new();

    if !path.exists() {
        return Err(IndexerError::PathNotFound(path.to_path_buf()));
    }

    dirs_to_visit.push(path.to_path_buf());

    while let Some(current_dir) = dirs_to_visit.pop() {
        for entry in fs::read_dir(&current_dir)
            .map_err(|_| IndexerError::DirectoryAccess(current_dir.clone()))?
        {
            let entry = entry?;
            let metadata = entry.metadata()?;

            if metadata.is_file() {
                entries.push(FileEntry {
                    path: entry.path(),
                    size: metadata.len(),
                });
            } else if metadata.is_dir() {
                dirs_to_visit.push(entry.path());
            }
        }
    }

    Ok(entries)
}
