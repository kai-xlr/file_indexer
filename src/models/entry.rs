use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, serde::Serialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_hidden: bool,
    pub is_executable: bool,
}

impl FileEntry {
    pub fn new(path: PathBuf) -> Result<Self, crate::error::IndexerError> {
        let metadata = fs::metadata(&path)?;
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

    pub fn extension(&self) -> Option<&str> {
        self.path.extension()?.to_str()
    }

    pub fn filename(&self) -> Option<&str> {
        self.path.file_name()?.to_str()
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    fn is_hidden_file(path: &Path) -> bool {
        path.file_name()
            .map(|name| name.to_string_lossy().starts_with('.'))
            .unwrap_or(false)
    }

    #[cfg(unix)]
    fn is_executable_file(metadata: &fs::Metadata) -> bool {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }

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
