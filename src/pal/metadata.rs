use std::path::Path;

/// Standard cross-platform file metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardMetadata {
    /// File size in bytes.
    pub size_bytes: u64,
    /// Last modified time as a Unix timestamp (seconds since epoch).
    pub modified_time: u64, // Unix timestamp in seconds
    /// Indicates if the file is read-only.
    pub is_read_only: bool,
    /// Indicates if the file is hidden.
    pub is_hidden: bool,
}

/// Provides native OS file metadata.
pub trait MetadataProvider {
    /// Retrieves standard metadata for a given file or directory path.
    /// Returns `Some(StandardMetadata)` if successful, or `None` if the metadata could not be read.
    fn get_metadata(&self, path: &Path) -> Option<StandardMetadata>;
}
