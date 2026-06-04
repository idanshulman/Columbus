use std::path::Path;
use image::RgbaImage;

pub trait ThumbnailProvider {
    fn get_thumbnail(&self, path: &Path, size: u32) -> Option<RgbaImage>;
}
