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
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("streets.rs"),
        streets(&root),
    )
    .unwrap();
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

fn streets(root: &Path) -> String {
    let mut code = String::new();
    let mut entries = Vec::new();
    for kind in ["road", "intersection"] {
        let folder = root.join(format!("{kind}s/us/ga/bibb"));
        println!("cargo::rerun-if-changed={}", folder.display());
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let recipe = path.join("geometry/mod.rs");
            if recipe.is_file() {
                let id = path.file_name().unwrap().to_str().unwrap();
                assert!(id.bytes().all(|b| b.is_ascii_digit()));
                entries.push((format!("{kind}-{id}"), recipe));
            }
        }
    }
    entries.sort();
    for (i, (_, path)) in entries.iter().enumerate() {
        writeln!(code, "#[path = {path:?}] mod piece_{i};").unwrap();
    }
    code.push_str("const STREETS: &[(&str, fn(&mut Scene))] = &[\n");
    for (i, (key, _)) in entries.iter().enumerate() {
        writeln!(code, "({key:?}, piece_{i}::build),").unwrap();
    }
    code.push_str("];\n");
    code
}
