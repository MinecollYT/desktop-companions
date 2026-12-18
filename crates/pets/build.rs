//! Bettet alle Laufzeit-Assets (PNG, WAV) aus `assets/` ein, ausser Mockups und
//! Alt-Sprites. Neue Dateien (z. B. finale Sprite-Sheets) landen so automatisch in der Exe.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

const SKIP_DIRS: &[&str] = &["mockups", "sprites"];

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if dir == root && SKIP_DIRS.contains(&name) {
                continue;
            }
            walk(root, &p, out);
        } else if matches!(p.extension().and_then(|e| e.to_str()), Some("png" | "wav")) {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../assets").canonicalize().expect("assets/ fehlt");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    walk(&root, &root, &mut files);
    let mut src = String::from("pub static EMBEDDED: &[(&str, &[u8])] = &[\n");
    for (rel, path) in &files {
        let _ = writeln!(src, "    ({rel:?}, include_bytes!({:?})),", path.to_string_lossy());
    }
    src.push_str("];\n");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("embedded.rs");
    fs::write(out, src).unwrap();
}
