use std::path::Path;
use windows::Win32::Graphics::Gdi::{BITMAP, GetBitmapBits, GetObjectW};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo};
use windows::core::PCWSTR;

use super::{WindowsProvider, to_pcwstr};
use crate::pal::{IconProvider, RawImage};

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
