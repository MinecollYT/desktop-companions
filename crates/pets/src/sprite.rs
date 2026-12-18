//! Platzhalter-Sprite (Ente, 32x32 RGBA aus assets/sprites). Echte Asset-Pipeline
//! (PNG/Mod-Ordner, Accessoire-Layer mit Ankerpunkten) folgt in spaeteren Meilensteinen.

use std::ptr::null_mut;

use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HICON, ICONINFO};

pub const SPRITE: usize = 32;
static ENTE: &[u8; SPRITE * SPRITE * 4] = include_bytes!("../../../assets/sprites/ente_idle.rgba");

/// Frames als premultiplied BGRA (u32 = 0xAARRGGBB in little endian = B,G,R,A).
pub struct Frames(Vec<[u32; SPRITE * SPRITE]>);

fn to_bgra_premul(rgba: &[u8]) -> [u32; SPRITE * SPRITE] {
    let mut out = [0u32; SPRITE * SPRITE];
    for (i, p) in rgba.as_chunks::<4>().0.iter().enumerate() {
        let a = p[3] as u32;
        let pm = |c: u8| (c as u32 * a + 127) / 255;
        out[i] = (a << 24) | (pm(p[0]) << 16) | (pm(p[1]) << 8) | pm(p[2]);
    }
    out
}

impl Frames {
    pub fn new() -> Self {
        let idle = to_bgra_premul(ENTE);
        // Frame 2: ganze Figur 1 px hoch (einfaches Wippen beim Laufen)
        let mut bob = [0u32; SPRITE * SPRITE];
        bob[..SPRITE * (SPRITE - 1)].copy_from_slice(&idle[SPRITE..]);
        Frames(vec![idle, bob])
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Nearest-neighbor-Skalierung in den Zielpuffer (Breite = SPRITE*scale).
    pub fn blit(&self, frame: usize, mirror: bool, scale: usize, dst: &mut [u32]) {
        let src = &self.0[frame];
        let w = SPRITE * scale;
        for y in 0..SPRITE {
            let row = &src[y * SPRITE..(y + 1) * SPRITE];
            for x in 0..SPRITE {
                let p = row[if mirror { SPRITE - 1 - x } else { x }];
                for dy in 0..scale {
                    let o = (y * scale + dy) * w + x * scale;
                    dst[o..o + scale].fill(p);
                }
            }
        }
    }

    /// Tray-Icon aus Frame 0 (32x32, 32 bpp mit Alpha).
    pub fn make_icon(&self) -> HICON {
        unsafe {
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SPRITE as i32,
                biHeight: -(SPRITE as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut core::ffi::c_void = null_mut();
            let color =
                CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            // Sprite hat nur Alpha 0/255, premultiplied == straight
            std::ptr::copy_nonoverlapping(self.0[0].as_ptr(), bits as *mut u32, SPRITE * SPRITE);
            let mask = CreateBitmap(SPRITE as i32, SPRITE as i32, 1, 1, null_mut());
            let info = ICONINFO {
                fIcon: 1,
                xHotspot: 0,
                yHotspot: 0,
                hbmMask: mask,
                hbmColor: color,
            };
            let icon = CreateIconIndirect(&info);
            DeleteObject(color);
            DeleteObject(mask);
            icon
        }
    }
}
