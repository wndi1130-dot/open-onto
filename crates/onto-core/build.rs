#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = match env::var("CARGO_MANIFEST_DIR") {
        Ok(v) => PathBuf::from(v),
        Err(_) => return,
    };
    let lenses_dir = manifest_dir.join("../../lenses");
    println!("cargo:rerun-if-changed={}", lenses_dir.display());

    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(rd) = fs::read_dir(&lenses_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_file()
                && path.extension().and_then(|s| s.to_str()) == Some("toml")
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            {
                println!("cargo:rerun-if-changed={}", path.display());
                entries.push((stem.to_owned(), path));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_default());
    let dest = out_dir.join("builtin_lenses.rs");
    let mut code = String::from("pub const BUILTIN_LENSES: &[(&str, &str)] = &[\n");
    for (stem, path) in &entries {
        let content = fs::read_to_string(path).unwrap_or_default();
        code.push_str(&format!("    ({stem:?}, {content:?}),\n"));
    }
    code.push_str("];\n");
    let _ = fs::write(dest, code);
}
