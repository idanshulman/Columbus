use image::RgbaImage;
use std::path::Path;

/// Provides a native OS file or folder icon.
pub trait IconProvider {
    /// Extracts the system icon for a given file or directory path.
    /// Returns `Some(RgbaImage)` if successful, or `None` if the icon could not be extracted.
    fn get_icon(&self, path: &Path) -> Option<RgbaImage>;
}
