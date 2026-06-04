use std::path::Path;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY, GetFileAttributesW, INVALID_FILE_ATTRIBUTES,
};
use windows::core::PCWSTR;

use super::{WindowsProvider, to_pcwstr};
use crate::pal::{MetadataProvider, StandardMetadata};

impl MetadataProvider for WindowsProvider {
    fn get_metadata(&self, path: &Path) -> Option<StandardMetadata> {
        let path_w = to_pcwstr(path);
        let attributes = unsafe { GetFileAttributesW(PCWSTR(path_w.as_ptr())) };

        if attributes == INVALID_FILE_ATTRIBUTES {
            // Fallback to std::fs for basic metadata if Win32 API fails
            if let Ok(meta) = std::fs::metadata(path) {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);

                return Some(StandardMetadata {
                    size_bytes: meta.len(),
                    modified_time: modified,
                    is_read_only: meta.permissions().readonly(),
                    is_hidden: false,
                });
            }
            return None;
        }

        let is_hidden = (attributes & FILE_ATTRIBUTE_HIDDEN.0) != 0;
        let is_read_only = (attributes & FILE_ATTRIBUTE_READONLY.0) != 0;

        let mut size_bytes = 0;
        let mut modified_time = 0;

        if let Ok(meta) = std::fs::metadata(path) {
            size_bytes = meta.len();
            if let Ok(time) = meta.modified()
                && let Ok(duration) = time.duration_since(std::time::UNIX_EPOCH)
            {
                modified_time = duration.as_secs();
            }
        }

        Some(StandardMetadata {
            size_bytes,
            modified_time,
            is_read_only,
            is_hidden,
        })
    }
}
