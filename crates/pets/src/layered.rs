//! Layered window with its own DIB section (premultiplied BGRA) and UpdateLayeredWindow.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::gfx::Image;

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub struct Layered {
    pub hwnd: HWND,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
    pub pos: (i32, i32),
    pub visible: bool,
}

impl Layered {
    /// `click_through` = WS_EX_TRANSPARENT (e.g. footprints).
    pub fn new(class: &[u16], w: i32, h: i32, click_through: bool) -> Layered {
        let mut ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        if click_through {
            ex |= WS_EX_TRANSPARENT;
        }
        unsafe {
            let hinst = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
            let hwnd = CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, w, h, null_mut(), null_mut(), hinst, null());
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            let mut l = Layered { hwnd, dc, dib: null_mut(), old: null_mut(), bits: null_mut(), w: 0, h: 0, pos: (i32::MIN, i32::MIN), visible: false };
            l.resize(w, h);
            l
        }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if w == self.w && h == self.h && !self.dib.is_null() {
            return;
        }
        unsafe {
            if !self.dib.is_null() {
                SelectObject(self.dc, self.old);
                DeleteObject(self.dib);
            }
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w.max(1),
                biHeight: -h.max(1),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut core::ffi::c_void = null_mut();
            self.dib = CreateDIBSection(self.dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            self.old = SelectObject(self.dc, self.dib);
            self.bits = bits as *mut u32;
            self.w = w.max(1);
            self.h = h.max(1);
        }
    }

    pub fn buf(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
    }

    /// Set content and position, `alpha` = overall opacity.
    pub fn present(&mut self, x: i32, y: i32, alpha: u8) {
        let pt = POINT { x, y };
        let sz = SIZE { cx: self.w, cy: self.h };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe {
            GdiFlush();
            UpdateLayeredWindow(self.hwnd, null_mut(), &pt, &sz, self.dc, &src, 0, &blend, ULW_ALPHA);
        }
        self.pos = (x, y);
        self.show(true);
    }

    /// Move only (without redrawing).
    pub fn move_to(&mut self, x: i32, y: i32) {
        if self.pos != (x, y) {
            unsafe {
                SetWindowPos(self.hwnd, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
            self.pos = (x, y);
        }
    }

    /// Move into a DeferWindowPos block (`hdwp` null = immediately). Returns the new block.
    pub fn defer_move(&mut self, hdwp: HDWP, x: i32, y: i32) -> HDWP {
        if self.pos == (x, y) {
            return hdwp;
        }
        self.pos = (x, y);
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            if hdwp.is_null() {
                SetWindowPos(self.hwnd, null_mut(), x, y, 0, 0, flags);
                return hdwp;
            }
            let h = DeferWindowPos(hdwp, self.hwnd, null_mut(), x, y, 0, 0, flags);
            if h.is_null() {
                SetWindowPos(self.hwnd, null_mut(), x, y, 0, 0, flags);
            }
            h
        }
    }

    pub fn show(&mut self, on: bool) {
        if self.visible != on {
            unsafe { ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
            self.visible = on;
        }
    }
}

impl Drop for Layered {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.old);
            DeleteObject(self.dib);
            DeleteDC(self.dc);
        }
    }
}

/// Mean luminance (0..1) of a small screen rectangle via BitBlt (one-off, e.g. when creating
/// an effect layer). None if the screen cannot be read.
pub fn screen_luma(x: i32, y: i32, w: i32, h: i32) -> Option<f32> {
    let (w, h) = (w.clamp(1, 256), h.clamp(1, 16));
    unsafe {
        let screen = GetDC(null_mut());
        if screen.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(screen);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = null_mut();
        let dib = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let mut out = None;
        if !dib.is_null() {
            let old = SelectObject(dc, dib);
            if BitBlt(dc, 0, 0, w, h, screen, x, y, SRCCOPY) != 0 {
                GdiFlush();
                let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
                let sum: f32 = px
                    .iter()
                    .map(|&p| 0.2126 * ((p >> 16) & 0xFF) as f32 + 0.7152 * ((p >> 8) & 0xFF) as f32 + 0.0722 * (p & 0xFF) as f32)
                    .sum();
                out = Some(sum / (px.len() as f32 * 255.0));
            }
            SelectObject(dc, old);
            DeleteObject(dib);
        }
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        out
    }
}

/// Text box: measures text, draws background shape and text into a layered window.
/// GDI clears the alpha channel when drawing text; afterwards it is restored from the shape.
pub struct TextBox<'a> {
    pub text: &'a str,
    pub bg: u32,
    pub fg: u32,
    pub border: u32,
    pub max_w: i32,
    pub font_px: i32,
    pub pad: i32,
    /// Pixel corner (cut off square) and tail at the bottom.
    pub tail: bool,
}

fn font(px: i32) -> HFONT {
    let face = wide("Segoe UI");
    unsafe {
        CreateFontW(-px, 0, 0, 0, FW_SEMIBOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_QUALITY as u32, (DEFAULT_PITCH | FF_DONTCARE) as u32, face.as_ptr())
    }
}

fn colorref(c: u32) -> COLORREF {
    // 0xRRGGBB -> 0x00BBGGRR
    ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
}

impl TextBox<'_> {
    /// Speech bubble body (pixel frame plus text, no tail) as an image, at least `min` wide and
    /// high so the tail always fits. The tail is added by `bubble::draw`.
    pub fn render_body(&self, class: &[u16], unit: i32, min: i32) -> Image {
        let text: Vec<u16> = self.text.encode_utf16().collect();
        unsafe {
            let f = font(self.font_px);
            let mut l = Layered::new(class, 1, 1, false);
            let old_font = SelectObject(l.dc, f);
            let mut r = RECT { left: 0, top: 0, right: self.max_w - 2 * self.pad, bottom: 0 };
            DrawTextW(l.dc, text.as_ptr(), text.len() as i32, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
            let (w, h) = ((r.right + 2 * self.pad).max(min), (r.bottom + 2 * self.pad).max(min));
            l.resize(w, h);
            let mut img = crate::bubble::frame(w, h, unit, 0xFF00_0000 | self.border, 0xFF00_0000 | self.bg);
            l.buf().copy_from_slice(&img.px);
            SetBkMode(l.dc, TRANSPARENT as i32);
            SetTextColor(l.dc, colorref(self.fg));
            let (x0, y0) = ((w - r.right) / 2, (h - r.bottom) / 2);
            let mut tr = RECT { left: x0, top: y0, right: x0 + r.right, bottom: y0 + r.bottom };
            DrawTextW(l.dc, text.as_ptr(), text.len() as i32, &mut tr, DT_WORDBREAK | DT_NOPREFIX);
            GdiFlush();
            let buf = l.buf();
            for (d, &s) in img.px.iter_mut().zip(buf.iter()) {
                if *d != 0 {
                    *d = s | 0xFF00_0000;
                }
            }
            SelectObject(l.dc, old_font);
            DeleteObject(f);
            img
        }
    }

    /// Creates the window with finished content (not shown yet).
    pub fn render(&self, class: &[u16]) -> Layered {
        let text: Vec<u16> = self.text.encode_utf16().collect();
        let tail_h = if self.tail { self.pad } else { 0 };
        unsafe {
            let f = font(self.font_px);
            let mut l = Layered::new(class, 1, 1, false);
            let old_font = SelectObject(l.dc, f);
            let mut r = RECT { left: 0, top: 0, right: self.max_w - 2 * self.pad, bottom: 0 };
            DrawTextW(l.dc, text.as_ptr(), text.len() as i32, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
            let (w, h) = (r.right + 2 * self.pad, r.bottom + 2 * self.pad + tail_h);
            l.resize(w, h);
            let body_h = h - tail_h;
            let shape = |x: i32, y: i32| -> Option<u32> {
                let b = self.pad / 3;
                // Pixel corners: 2x2 cut off
                let corner = (x < b || x >= w - b) && (y < b || y >= body_h - b);
                if y < body_h {
                    if corner {
                        return None;
                    }
                    let edge = x < b / 2 + 1 || x >= w - b / 2 - 1 || y < b / 2 + 1 || y >= body_h - b / 2 - 1;
                    return Some(if edge { self.border } else { self.bg });
                }
                // Tail bottom left
                let ty = y - body_h;
                let tx = x - self.pad;
                (tx >= 0 && tx < tail_h - ty).then_some(if tx == 0 || tx == tail_h - ty - 1 { self.border } else { self.bg })
            };
            let buf = l.buf();
            for y in 0..h {
                for x in 0..w {
                    buf[(y * w + x) as usize] = shape(x, y).map_or(0, |c| 0xFF00_0000 | c);
                }
            }
            SetBkMode(l.dc, TRANSPARENT as i32);
            SetTextColor(l.dc, colorref(self.fg));
            let mut tr = RECT { left: self.pad, top: self.pad, right: w - self.pad, bottom: body_h - self.pad };
            DrawTextW(l.dc, text.as_ptr(), text.len() as i32, &mut tr, DT_WORDBREAK | DT_NOPREFIX);
            GdiFlush();
            let buf = l.buf();
            for y in 0..h {
                for x in 0..w {
                    let i = (y * w + x) as usize;
                    buf[i] = if shape(x, y).is_some() { buf[i] | 0xFF00_0000 } else { 0 };
                }
            }
            SelectObject(l.dc, old_font);
            DeleteObject(f);
            l
        }
    }
}
