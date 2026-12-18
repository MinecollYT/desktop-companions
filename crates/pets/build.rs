//! Bettet genau die Assets ein, die `crates/core/builtin/builtin.toml` referenziert,
//! plus fest verdrahtete Dateien. Keine Mockups, Vorschauen oder Alt-PNGs in der Exe.
//! Fehlt eine referenzierte `.ogg`, wird die gleichnamige `.wav` genommen.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

/// Im Code fest verdrahtet (kein Katalog-Feld).
const HARDWIRED: &[&str] = &["items/footprint.png"];

/// Alle "...png"/"...ogg"/"...wav"-Strings aus dem TOML-Text.
fn referenced(toml: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in toml.split('"').skip(1).step_by(2) {
        if [".png", ".ogg", ".wav"].iter().any(|e| part.ends_with(e)) && !out.iter().any(|o| o == part) {
            out.push(part.to_string());
        }
    }
    out
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../assets").canonicalize().expect("assets/ fehlt");
    let builtin = manifest.join("../core/builtin/builtin.toml");
    println!("cargo:rerun-if-changed={}", builtin.display());
    println!("cargo:rerun-if-changed={}", root.display());
    let text = fs::read_to_string(&builtin).expect("builtin.toml fehlt");
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for rel in referenced(&text).iter().map(String::as_str).chain(HARDWIRED.iter().copied()) {
        let mut cands = vec![rel.to_string()];
        if let Some(stem) = rel.strip_suffix(".ogg") {
            cands.push(format!("{stem}.wav"));
        }
        match cands.into_iter().map(|c| (c.clone(), root.join(&c))).find(|(_, p)| p.is_file()) {
            Some((r, p)) => {
                if !files.iter().any(|(x, _)| *x == r) {
                    files.push((r, p));
                }
            }
            None => println!("cargo:warning=Asset fehlt: {rel}"),
        }
    }
    files.sort();
    let mut src = String::from("pub static EMBEDDED: &[(&str, &[u8])] = &[\n");
    for (rel, path) in &files {
        let _ = writeln!(src, "    ({rel:?}, include_bytes!({:?})),", path.to_string_lossy());
    }
    src.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("embedded.rs"), src).unwrap();

    // App-Icon als Ressource 1 (Explorer, Tray per LoadImageW)
    let rc = root.join("icon/app.rc");
    println!("cargo:rerun-if-changed={}", rc.display());
    embed_resource::compile(&rc, embed_resource::NONE).manifest_optional().unwrap();
}
