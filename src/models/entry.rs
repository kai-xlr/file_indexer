use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Represents a file entry with metadata
///
/// This struct contains information about a file including its path,
/// size, modification time, and various file attributes.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FileEntry {
    /// The absolute path to the file
    pub path: PathBuf,
    /// File size in bytes
    pub size: u64,
    /// Last modification time, if available
    pub modified: Option<SystemTime>,
    /// Whether the file is hidden (starts with '.')
    pub is_hidden: bool,
    /// Whether the file has execute permissions
    pub is_executable: bool,
}

impl FileEntry {
    /// Creates a new FileEntry from a file path
    ///
    /// # Arguments
    ///
    /// * `path` - The path to the file
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the FileEntry or an IndexerError
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use std::path::PathBuf;
    /// use file_indexer::models::FileEntry;
    ///
    /// let entry = FileEntry::new(PathBuf::from("existing_file.txt"))?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new(path: PathBuf) -> Result<Self, crate::error::IndexerError> {
        let metadata = fs::metadata(&path).map_err(|e| {
            crate::error::IndexerError::index_error(
                format!("Failed to read file metadata: {}", e),
                Some(&path),
            )
        })?;

        let modified = metadata.modified().ok();
        let is_hidden = Self::is_hidden_file(&path);
        let is_executable = Self::is_executable_file(&metadata);

        Ok(Self {
            path,
            size: metadata.len(),
            modified,
            is_hidden,
            is_executable,
        })
    }

    /// Returns the file extension without the leading dot
    ///
    /// # Returns
    ///
    /// Returns `Some(&str)` with the extension if present, `None` otherwise
    pub fn extension(&self) -> Option<&str> {
        self.path.extension()?.to_str()
    }

    /// Returns the filename without the directory path
    ///
    /// # Returns
    ///
    /// Returns `Some(&str)` with the filename if present, `None` otherwise
    pub fn filename(&self) -> Option<&str> {
        self.path.file_name()?.to_str()
    }

    /// Checks if the file is empty (0 bytes)
    ///
    /// # Returns
    ///
    /// Returns `true` if the file is empty, `false` otherwise
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Determines if a file is hidden by checking if it starts with a dot
    ///
    /// # Arguments
    ///
    /// * `path` - The path to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the file is hidden, `false` otherwise
    fn is_hidden_file(path: &Path) -> bool {
        path.file_name()
            .map(|name| name.to_string_lossy().starts_with('.'))
            .unwrap_or(false)
    }

    /// Checks if a file has execute permissions (Unix only)
    ///
    /// # Arguments
    ///
    /// * `metadata` - The file metadata to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the file has execute permissions, `false` otherwise
    #[cfg(unix)]
    fn is_executable_file(metadata: &fs::Metadata) -> bool {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }

    /// Checks if a file has execute permissions (Windows stub)
    ///
    /// On Windows, this method always returns false for simplicity
    ///
    /// # Arguments
    ///
    /// * `_metadata` - The file metadata (unused on Windows)
    ///
    /// # Returns
    ///
    /// Always returns `false` on Windows
    #[cfg(not(unix))]
    fn is_executable_file(_metadata: &fs::Metadata) -> bool {
        false // Simplified for Windows
    }
}
impl std::fmt::Display for FileEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} bytes", self.path.display(), self.size)
    }
}
