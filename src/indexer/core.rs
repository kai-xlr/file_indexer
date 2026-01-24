use crate::error::Result;
use crate::models::FileEntry;
use ignore::WalkBuilder;
use std::path::Path;

pub struct Indexer {
    include_hidden: bool,
    max_depth: Option<usize>,
    follow_symlinks: bool,
}

impl Indexer {
    pub fn new() -> Self {
        Self {
            include_hidden: false,
            max_depth: None,
            follow_symlinks: false,
        }
    }

    pub fn with_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }

    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = Some(depth);
        self
    }

    pub fn with_follow_symlinks(mut self, follow: bool) -> Self {
        self.follow_symlinks = follow;
        self
    }

    pub fn index<P: AsRef<Path>>(&self, root: P) -> Result<Vec<FileEntry>> {
        let mut files = Vec::new();

        let root_path = root.as_ref();
        let mut builder = WalkBuilder::new(root_path);
        builder.hidden(!self.include_hidden);
        builder.git_ignore(true);
        builder.follow_links(self.follow_symlinks);

        if let Some(depth) = self.max_depth {
            builder.max_depth(Some(depth));
        }
        for result in builder.build() {
            let entry = result?;
            if entry.file_type().map_or(false, |ft| ft.is_file()) {
                match FileEntry::new(entry.path().to_path_buf()) {
                    Ok(file_entry) => files.push(file_entry),
                    Err(e) => {
                        eprintln!("Warning: Failed to index {}: {}", entry.path().display(), e)
                    }
                }
            }
        }
        Ok(files)
    }
}
