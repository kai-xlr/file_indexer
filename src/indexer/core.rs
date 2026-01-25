use crate::error::Result;
use crate::models::FileEntry;
use crate::utils::{
    create_discovery_progress_bar, create_processing_progress_bar, update_progress_bar,
};
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// File system indexer that discovers and processes files
///
/// The Indexer provides configurable options for traversing directories
/// and extracting file metadata with progress tracking.
pub struct Indexer {
    /// Whether to include hidden files (starting with '.')
    include_hidden: bool,
    /// Maximum depth for directory traversal
    max_depth: Option<usize>,
    /// Whether to follow symbolic links
    follow_symlinks: bool,
}

impl Default for Indexer {
    fn default() -> Self {
        Self::new()
    }
}

impl Indexer {
    /// Creates a new Indexer with default settings
    ///
    /// # Default settings:
    /// - Hidden files are excluded
    /// - No depth limit
    /// - Symbolic links are not followed
    ///
    /// # Returns
    ///
    /// Returns a new Indexer instance
    ///
    /// # Example
    ///
    /// ```rust
    /// use file_indexer::indexer::Indexer;
    ///
    /// let indexer = Indexer::new();
    /// ```
    pub fn new() -> Self {
        Self {
            include_hidden: false,
            max_depth: None,
            follow_symlinks: false,
        }
    }

    /// Sets whether to include hidden files in the index
    ///
    /// # Arguments
    ///
    /// * `include` - If true, hidden files will be included
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_hidden(mut self, include: bool) -> Self {
        self.include_hidden = include;
        self
    }

    /// Sets the maximum depth for directory traversal
    ///
    /// # Arguments
    ///
    /// * `depth` - Maximum directory depth to traverse
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = Some(depth);
        self
    }

    /// Sets whether to follow symbolic links
    ///
    /// # Arguments
    ///
    /// * `follow` - If true, symbolic links will be followed
    ///
    /// # Returns
    ///
    /// Returns self for method chaining
    pub fn with_follow_symlinks(mut self, follow: bool) -> Self {
        self.follow_symlinks = follow;
        self
    }

    /// Creates a progress bar for the file discovery phase
    ///
    /// # Returns
    ///
    /// Returns a spinner progress bar for file discovery
    ///
    /// Indexes files in the specified directory path sequentially
    ///
    /// This method performs a two-phase operation:
    /// 1. Discovery phase - finds all files matching the criteria
    /// 2. Processing phase - extracts metadata from each file
    ///
    /// # Arguments
    ///
    /// * `root` - The root directory path to index
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing a vector of FileEntry or an IndexerError
    ///
    /// # Example
    ///
    /// ```rust
    /// use file_indexer::indexer::Indexer;
    ///
    /// let indexer = Indexer::new();
    /// let entries = indexer.index("/path/to/directory")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn index<P: AsRef<Path>>(&self, root: P) -> Result<Vec<FileEntry>> {
        let mut builder = WalkBuilder::new(root.as_ref());
        builder.hidden(!self.include_hidden);
        builder.git_ignore(true);
        builder.follow_links(self.follow_symlinks);
        if let Some(depth) = self.max_depth {
            builder.max_depth(Some(depth));
        }

        // Phase 1: Discovery
        //
        // The discovery phase traverses the directory tree using the ignore crate
        // which provides efficient file system walking with support for .gitignore
        // rules and other filtering mechanisms. This phase builds a complete list
        // of file paths to be processed in the second phase.
        let discovery_bar = create_discovery_progress_bar();
        let mut file_count = 0u64;

        // Pre-allocate with reasonable capacity based on discovered count
        let mut file_paths: Vec<PathBuf> = Vec::with_capacity(file_count as usize);

        for entry in builder.build() {
            file_count += 1;
            if file_count.is_multiple_of(100) {
                discovery_bar.set_message(format!("Discovered {} files...", file_count));
            }

            if let Ok(entry) = entry
                && entry.file_type().is_some_and(|ft| ft.is_file()) {
                    file_paths.push(entry.path().to_path_buf());
                }
        }

        discovery_bar.finish_with_message(format!("Found {} files to process", file_paths.len()));

        // Phase 2: Processing
        //
        // The processing phase iterates through the discovered file paths
        // and creates FileEntry instances for each file. This involves:
        // - Reading file metadata (size, timestamps, permissions)
        // - Determining file attributes (hidden, executable)
        // - Handling errors gracefully by logging warnings
        let processing_bar = create_processing_progress_bar(file_paths.len() as u64);
        let mut files = Vec::with_capacity(file_paths.len());

        for (i, path) in file_paths.iter().enumerate() {
            match FileEntry::new(path.clone()) {
                Ok(file_entry) => files.push(file_entry),
                Err(e) => {
                    // Error recovery strategy: log the error and continue processing
                    eprintln!("Warning: Failed to index {}: {}", path.display(), e);
                    // Continue processing other files instead of failing completely
                }
            }

            update_progress_bar(&processing_bar, (i + 1) as u64, 100);
        }

        processing_bar.finish_with_message("Indexing complete!");
        Ok(files)
    }

    /// Indexes files in the specified directory path using parallel processing
    ///
    /// This method performs the same two-phase operation as `index()`,
    /// but processes files in parallel using Rayon for improved performance
    /// on large directories.
    ///
    /// # Arguments
    ///
    /// * `root` - The root directory path to index
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing a vector of FileEntry or an IndexerError
    ///
    /// # Example
    ///
    /// ```rust
    /// use file_indexer::indexer::Indexer;
    ///
    /// let indexer = Indexer::new();
    /// let entries = indexer.index_parallel("/path/to/directory")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn index_parallel<P: AsRef<Path>>(&self, root: P) -> Result<Vec<FileEntry>> {
        let mut builder = WalkBuilder::new(root.as_ref());
        builder.hidden(!self.include_hidden);
        builder.git_ignore(true);
        builder.follow_links(self.follow_symlinks);
        if let Some(depth) = self.max_depth {
            builder.max_depth(Some(depth));
        }

        // Phase 1: Discovery (same as serial)
        let discovery_bar = create_discovery_progress_bar();
        let mut file_count = 0u64;

        // Pre-allocate with reasonable capacity based on discovered count
        let mut file_paths: Vec<PathBuf> = Vec::with_capacity(file_count as usize);

        for entry in builder.build() {
            file_count += 1;
            if file_count.is_multiple_of(100) {
                discovery_bar.set_message(format!("Discovered {} files...", file_count));
            }

            if let Ok(entry) = entry
                && entry.file_type().is_some_and(|ft| ft.is_file()) {
                    file_paths.push(entry.path().to_path_buf());
                }
        }

        discovery_bar.finish_with_message(format!("Found {} files to process", file_paths.len()));

        // Phase 2: Parallel Processing
        //
        // The parallel processing phase uses Rayon to distribute the FileEntry
        // creation across multiple threads. Key considerations:
        // - Each FileEntry::new() call is independent and thread-safe
        // - Atomic counter tracks progress for UI updates
        // - Errors are logged but don't stop processing of other files
        // - The result is filtered to exclude failed entries
        let processing_bar = create_processing_progress_bar(file_paths.len() as u64);
        let processed_count = AtomicUsize::new(0);

        // Pre-allocate with capacity to reduce reallocations
        let mut files: Vec<FileEntry> = Vec::with_capacity(file_paths.len());

        let results: Vec<Option<FileEntry>> = file_paths
            .par_iter()
            .map(|path| {
                // Error recovery: log but don't propagate errors to avoid stopping parallel processing
                let result = match FileEntry::new(path.clone()) {
                    Ok(entry) => Some(entry),
                    Err(e) => {
                        eprintln!("Warning: Failed to index {}: {}", path.display(), e);
                        None // Skip this file but continue with others
                    }
                };

                let count = processed_count.fetch_add(1, Ordering::Relaxed) + 1;
                update_progress_bar(&processing_bar, count as u64, 100);

                result
            })
            .collect();

        // Filter out None results and collect into pre-allocated vector
        files.extend(results.into_iter().flatten());

        processing_bar.finish_with_message("Parallel indexing complete!");
        Ok(files)
    }
}
