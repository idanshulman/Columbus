use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandardMetadata {
    pub size_bytes: u64,
    pub modified_time: u64, // Unix timestamp in seconds
    pub is_read_only: bool,
    pub is_hidden: bool,
}

pub trait MetadataProvider {
    fn get_metadata(&self, path: &Path) -> Option<StandardMetadata>;
}
