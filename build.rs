//! Embeds the model configs, and compiles africa-g2p's C converter for the Africa TTS model.

use std::fmt::Write as _;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let configs_dir = manifest_dir.join("configs");
    println!("cargo:rerun-if-changed={}", configs_dir.display());

    let mut configs: Vec<(String, PathBuf)> = std::fs::read_dir(&configs_dir)
        .unwrap_or_else(|e| panic!("cannot list {}: {e}", configs_dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yaml"))
        .map(|path| {
            (
                path.file_stem().unwrap().to_string_lossy().into_owned(),
                path,
            )
        })
        .collect();
    configs.sort();
    let mut out = String::from("/// The configs of `configs/`, by model name.\n");
    out.push_str("pub const CONFIGS: &[(&str, &str)] = &[\n");
    for (name, path) in &configs {
        println!("cargo:rerun-if-changed={}", path.display());
        writeln!(out, "    ({name:?}, include_str!({path:?})),").unwrap();
    }
    out.push_str("];\n");
    let out_path = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("embedded.rs");
    std::fs::write(out_path, out).unwrap();

    let g2p = manifest_dir.join("third_party").join("afrig2p");
    println!("cargo:rerun-if-changed={}", g2p.display());
    cc::Build::new()
        .file(g2p.join("src/afrig2p.c"))
        .file(g2p.join("utf8proc/utf8proc.c"))
        .include(g2p.join("include"))
        .include(g2p.join("utf8proc"))
        .define("UTF8PROC_STATIC", None)
        .std("c99")
        .warnings(false)
        .opt_level(2)
        .compile("afrig2p");
}
