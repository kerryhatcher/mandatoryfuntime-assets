//! Embed the map and elevation tiles in deterministic order for standalone use.

use std::{env, fmt::Write, fs, path::Path};

const FOLDERS: [(&str, &str, &str); 5] = [
    ("MAP", "map", "txt"),
    ("GROUND_1M", "ground/1m", "tif"),
    ("GROUND_10M", "ground/10m", "tif"),
    ("GROUND_TRACKS", "ground/tracks", "tif"),
    ("GROUND_100M", "ground/100m", "tif"),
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
    let ground = data.join("ground");
    let index = ground.join("tiles.json");
    println!("cargo::rerun-if-changed={}", index.display());
    let tiles: serde_json::Value = serde_json::from_slice(&fs::read(index).unwrap()).unwrap();
    let out = std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap());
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
        for mut path in paths {
            if ending == "tif" {
                let key = path.strip_prefix(&ground).unwrap().to_str().unwrap().replace('\\', "/");
                let bytes = decode(&path, &tiles[&key]);
                path = out.join(key.replace('/', "_")).with_extension("bin");
                fs::write(&path, bytes).unwrap();
            }
            writeln!(code, "    {include}!({path:?}),").unwrap();
        }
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

// Keep the game reader unchanged. Recreate the exact little-endian buffers
// from the full resolution TIFF band, never from its display overviews.
fn decode(path: &Path, tile: &serde_json::Value) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    use tiff::decoder::{Decoder, DecodingResult};
    let mut decoder = Decoder::new(std::io::BufReader::new(fs::File::open(path).unwrap())).unwrap();
    let (w, h) = decoder.dimensions().unwrap();
    let DecodingResult::I16(samples) = decoder.read_image().unwrap() else {
        panic!("expected signed centimetres: {}", path.display());
    };
    assert_eq!(samples.len(), (w * h) as usize);
    let [step, x, z]: [i32; 3] = serde_json::from_value(tile["grid"].clone()).unwrap();
    let mut bytes = Vec::new();
    if let Some(squares) = tile["squares"].as_array() {
        for square in squares {
            let [a, b]: [i16; 2] = serde_json::from_value(square.clone()).unwrap();
            bytes.extend(a.to_le_bytes());
            bytes.extend(b.to_le_bytes());
            let i = (i32::from(a) * 5 - x) as usize;
            let j = (i32::from(b) * 5 - z) as usize;
            for row in j..j + 5 {
                let start = row * w as usize + i;
                bytes.extend(samples[start..start + 5].iter().flat_map(|v| v.to_le_bytes()));
            }
        }
    } else {
        bytes.extend([step, x, z, w as i32, h as i32].into_iter().flat_map(i32::to_le_bytes));
        bytes.extend(samples.into_iter().flat_map(i16::to_le_bytes));
    }
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        tile["sha256"],
        "height mismatch: {}",
        path.display()
    );
    bytes
}
