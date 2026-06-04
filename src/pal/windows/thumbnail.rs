use super::WindowsProvider;
use crate::pal::{IconProvider, RawImage, ThumbnailProvider};
use std::path::Path;

impl ThumbnailProvider for WindowsProvider {
    fn get_thumbnail(&self, path: &Path, _size: u32) -> Option<RawImage> {
        // Fallback to get_icon for now
        self.get_icon(path)
    }
}
