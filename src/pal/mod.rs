/// Platform Abstraction Layer (PAL).
///
/// This module provides cross-platform traits and types for extracting
/// native OS features like icons, metadata, and thumbnails.
pub mod icon;
pub mod metadata;
pub mod thumbnail;

#[cfg(windows)]
pub mod windows;

pub use icon::IconProvider;
pub use metadata::{MetadataProvider, StandardMetadata};
pub use thumbnail::ThumbnailProvider;

/// A raw image buffer represented in RGBA format.
pub type RawImage = image::RgbaImage;

/// The concrete implementation of the PAL providers for the current platform.
#[cfg(windows)]
pub type PlatformProvider = windows::WindowsProvider;

/// The concrete implementation of the PAL providers for the current platform.
#[cfg(not(windows))]
pub type PlatformProvider = StubProvider; // We will create a stub for now

#[cfg(not(windows))]
pub struct StubProvider;

#[cfg(not(windows))]
impl MetadataProvider for StubProvider {
    fn get_metadata(&self, _path: &std::path::Path) -> Option<StandardMetadata> {
        None
    }
}

#[cfg(not(windows))]
impl IconProvider for StubProvider {
    fn get_icon(&self, _path: &std::path::Path) -> Option<RawImage> {
        None
    }
}

#[cfg(not(windows))]
impl ThumbnailProvider for StubProvider {
    fn get_thumbnail(&self, _path: &std::path::Path, _size: u32) -> Option<RawImage> {
        None
    }
}
