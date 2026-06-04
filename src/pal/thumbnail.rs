use image::RgbaImage;
use std::path::Path;

/// Provides native OS file thumbnails (e.g., for images or videos).
pub trait ThumbnailProvider {
    /// Extracts a thumbnail of the requested size for a given file path.
    /// Returns `Some(RgbaImage)` if successful, or `None` if the thumbnail could not be extracted.
    fn get_thumbnail(&self, path: &Path, size: u32) -> Option<RgbaImage>;
}
