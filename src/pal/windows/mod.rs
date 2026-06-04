use std::os::windows::ffi::OsStrExt;
use std::path::Path;

mod icon;
mod metadata;
mod thumbnail;

pub struct WindowsProvider;

impl Default for WindowsProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsProvider {
    pub fn new() -> Self {
        Self
    }
}

pub(super) fn to_pcwstr(path: &Path) -> Vec<u16> {
    let mut encoded: Vec<u16> = path.as_os_str().encode_wide().collect();
    encoded.push(0);
    encoded
}
