use std::path::Path;
use image::RgbaImage;

pub trait IconProvider {
    fn get_icon(&self, path: &Path) -> Option<RgbaImage>;
}
