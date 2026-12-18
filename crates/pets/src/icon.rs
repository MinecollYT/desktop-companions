//! Tray-Icon aus Frame 0 eines Sheets.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HICON, ICONINFO};

use crate::gfx::Sheet;

pub fn from_sheet(sheet: &Sheet) -> HICON {
    let fs = sheet.fs as i32;
    unsafe {
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: fs,
            biHeight: -fs,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = null_mut();
        let color = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if color.is_null() {
            return null_mut();
        }
        let dst = std::slice::from_raw_parts_mut(bits as *mut u32, (fs * fs) as usize);
        for y in 0..sheet.fs {
            for x in 0..sheet.fs {
                // Icons erwarten nicht-premultiplied; die Sprites haben fast nur Alpha 0/255
                let p = sheet.img.get(x, y);
                let a = p >> 24;
                dst[(y * sheet.fs + x) as usize] = if a == 0 || a == 255 {
                    p
                } else {
                    let un = |c: u32| (((p >> c) & 0xFF) * 255 / a).min(255) << c;
                    (a << 24) | un(16) | un(8) | un(0)
                };
            }
        }
        let mask = CreateBitmap(fs, fs, 1, 1, null_mut());
        let info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info);
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}
