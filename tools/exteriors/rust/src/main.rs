//! Standalone Macon exterior mesh generator.
#![forbid(unsafe_code)]
#![allow(dead_code)]

use city::{
    Mat, Scene,
    world::{
        kit::{Model, wound},
        outdoors,
    },
};
use glam::{Vec2, Vec3};

mod batch;
#[rustfmt::skip]
#[path = "../../../../shared/furniture/benches.rs"]
mod benches;
mod city;
mod fronts;
mod junctions;
mod map;
mod types;
const GROUND_Y: f32 = -0.05;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--roads") {
        city::roads::extract();
    } else {
        city::layers::extract();
    }
}

#[cfg(test)]
mod tests {
    use super::city::world::parcels;
    use std::{collections::HashMap, fs, path::Path};

    #[test]
    fn every_manifest_has_one_local_recipe() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../parcels/us/ga/bibb");
        let mut modules: HashMap<_, _> = parcels::NAMES.iter().copied().zip(parcels::ALL).collect();
        assert_eq!(modules.len(), parcels::ALL.len());
        for entry in fs::read_dir(root).unwrap() {
            let pack = entry.unwrap().path();
            let path = pack.join("manifest.json");
            if !path.is_file() {
                continue;
            }
            let meta: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let Some(name) = meta["module"].as_str() else { continue };
            let recipe = modules
                .remove(name)
                .unwrap_or_else(|| panic!("unknown or duplicate module {name}"));
            assert!(pack.join("geometry/mod.rs").is_file(), "missing Rust source for {name}");
            assert_eq!(meta["address"], serde_json::json!(recipe.address), "{name}");
            assert_eq!(meta["parcel_ids"], serde_json::json!(recipe.numbers), "{name}");
        }
        assert!(modules.is_empty(), "unmatched modules: {:?}", modules.keys());
    }
}
