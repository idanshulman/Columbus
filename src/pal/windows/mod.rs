use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::Win32::Graphics::Gdi::{BITMAP, GetBitmapBits, GetObjectW};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY, FILE_FLAGS_AND_ATTRIBUTES, GetFileAttributesW,
    INVALID_FILE_ATTRIBUTES,
};
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo};
use windows::core::PCWSTR;

use crate::pal::{IconProvider, MetadataProvider, RawImage, StandardMetadata, ThumbnailProvider};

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

fn to_pcwstr(path: &Path) -> Vec<u16> {
    let mut encoded: Vec<u16> = path.as_os_str().encode_wide().collect();
    encoded.push(0);
    encoded
}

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

impl IconProvider for WindowsProvider {
    fn get_icon(&self, path: &Path) -> Option<RawImage> {
        let path_w = to_pcwstr(path);
        let mut shfi: SHFILEINFOW = unsafe { std::mem::zeroed() };

        let result = unsafe {
            SHGetFileInfoW(
                PCWSTR(path_w.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(0),
                Some(&mut shfi),
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            )
        };

        if result == 0 || shfi.hIcon.is_invalid() {
            return None;
        }

        let hicon = shfi.hIcon;

        // Extract icon data
        let mut icon_info = unsafe { std::mem::zeroed() };
        let image = if unsafe { GetIconInfo(hicon, &mut icon_info) }.is_ok() {
            let mut bmp = unsafe { std::mem::zeroed::<BITMAP>() };
            let cb_buffer = std::mem::size_of::<BITMAP>() as i32;

            if unsafe {
                GetObjectW(
                    icon_info.hbmColor,
                    cb_buffer,
                    Some(&mut bmp as *mut _ as *mut _),
                )
            } != 0
            {
                let width = bmp.bmWidth as u32;
                let height = bmp.bmHeight as u32;
                let bytes_per_pixel = (bmp.bmBitsPixel / 8) as usize;
                let buf_size = (width * height * bytes_per_pixel as u32) as usize;

                let mut buffer = vec![0u8; buf_size];
                let read_bytes = unsafe {
                    GetBitmapBits(
                        icon_info.hbmColor,
                        buf_size as i32,
                        buffer.as_mut_ptr() as *mut _,
                    )
                };

                if read_bytes > 0 {
                    // Convert BGRA to RGBA
                    let mut rgba_buffer = vec![0u8; (width * height * 4) as usize];
                    if bytes_per_pixel == 4 {
                        for i in 0..(width * height) as usize {
                            let src_idx = i * 4;
                            let dst_idx = i * 4;
                            rgba_buffer[dst_idx] = buffer[src_idx + 2]; // R
                            rgba_buffer[dst_idx + 1] = buffer[src_idx + 1]; // G
                            rgba_buffer[dst_idx + 2] = buffer[src_idx]; // B
                            rgba_buffer[dst_idx + 3] = buffer[src_idx + 3]; // A
                        }
                    } else {
                        // Handle other bit depths if needed, for now just create dummy or fail
                        // (Most SHGetFileInfo icons are 32bpp BGRA)
                    }
                    image::RgbaImage::from_raw(width, height, rgba_buffer)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        unsafe {
            let _ = DestroyIcon(hicon);
        };
        image
    }
}

impl ThumbnailProvider for WindowsProvider {
    fn get_thumbnail(&self, path: &Path, _size: u32) -> Option<RawImage> {
        // Fallback to get_icon for now
        self.get_icon(path)
    }
}
