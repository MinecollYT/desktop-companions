//! Tiergeraeusche ueber PlaySound aus dem Speicher (winmm, kein Audio-Framework).
//! Lautstaerke: PCM-Samples (16 Bit) werden beim Abspielen skaliert.

use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

#[derive(Default)]
pub struct Player {
    /// Muss leben, solange PlaySound asynchron daraus liest.
    buf: Vec<u8>,
}

/// Datenbereich (Offset, Laenge) und Bits pro Sample eines RIFF/WAVE.
fn wav_data(wav: &[u8]) -> Option<(usize, usize, u16)> {
    if wav.len() < 12 || &wav[..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let mut i = 12;
    let mut bits = 0;
    while i + 8 <= wav.len() {
        let id = &wav[i..i + 4];
        let len = u32::from_le_bytes(wav[i + 4..i + 8].try_into().ok()?) as usize;
        let body = i + 8;
        if id == b"fmt " && len >= 16 && body + 16 <= wav.len() {
            bits = u16::from_le_bytes([wav[body + 14], wav[body + 15]]);
        } else if id == b"data" {
            return Some((body, len.min(wav.len() - body), bits));
        }
        i = body + len + (len & 1);
    }
    None
}

/// Kopie mit skalierter Lautstaerke (nur 16-Bit-PCM, sonst unveraendert).
pub fn with_volume(wav: &[u8], vol: f32) -> Vec<u8> {
    let mut out = wav.to_vec();
    if let Some((off, len, 16)) = wav_data(wav) {
        let v = vol.clamp(0.0, 1.0);
        for s in out[off..off + len].as_chunks_mut::<2>().0 {
            let x = i16::from_le_bytes([s[0], s[1]]) as f32 * v;
            s.copy_from_slice(&(x as i16).to_le_bytes());
        }
    }
    out
}

impl Player {
    pub fn play(&mut self, wav: &[u8], vol: f32) {
        if vol <= 0.0 || wav_data(wav).is_none() {
            return;
        }
        self.stop();
        self.buf = with_volume(wav, vol);
        unsafe {
            PlaySoundW(self.buf.as_ptr() as *const u16, std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }

    pub fn stop(&mut self) {
        if !self.buf.is_empty() {
            unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) };
            self.buf = Vec::new();
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_wavs_parse_and_scale() {
        let wavs: Vec<_> = crate::assets::EMBEDDED.iter().filter(|(n, _)| n.ends_with(".wav")).collect();
        assert!(!wavs.is_empty());
        for (name, b) in wavs {
            let (off, len, bits) = wav_data(b).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(bits, 16, "{name}");
            let half = with_volume(b, 0.5);
            let peak = |w: &[u8]| w[off..off + len].as_chunks::<2>().0.iter().map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs()).max().unwrap();
            assert!(peak(&half) <= peak(b) / 2 + 1, "{name}");
        }
    }
}
