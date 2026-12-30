//! Embed the map and elevation tiles in deterministic order for standalone use.

use std::{env, fmt::Write, fs, path::Path};

const FOLDERS: [(&str, &str, &str); 5] = [
    ("MAP", "map", "txt"),
    ("GROUND_1M", "ground/1m", "bin"),
    ("GROUND_10M", "ground/10m", "bin"),
    ("GROUND_TRACKS", "ground/tracks", "bin"),
    ("GROUND_100M", "ground/100m", "bin"),
];

fn main() {
    let data = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("data");
    let mut code = String::new();
    println!("cargo::rerun-if-changed=build.rs");
    for (name, folder, ending) in FOLDERS {
        let folder = data.join(folder);
        println!("cargo::rerun-if-changed={}", folder.display());
        let entries = fs::read_dir(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
        let mut paths: Vec<_> = entries
            .map(|entry| entry.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == ending))
            .collect();
        assert!(!paths.is_empty(), "no data in {}", folder.display());
        // The same order on every computer.
        paths.sort();
        let (kind, include) = if ending == "txt" {
            ("str", "include_str")
        } else {
            ("[u8]", "include_bytes")
        };
        writeln!(code, "pub static {name}: &[&{kind}] = &[").unwrap();
        paths
            .iter()
            .for_each(|path| writeln!(code, "    {include}!({path:?}),").unwrap());
        writeln!(code, "];").unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("parts.rs"), code).unwrap();
}
