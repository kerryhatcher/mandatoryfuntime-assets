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
#[path = "../../../gameplay.rs"]
mod gameplay;
use city::world::kit::{Model as GameplayModel, Slab as GameplaySlab};
#[rustfmt::skip]
#[path = "../../../../shared/furniture/benches.rs"]
mod benches;
#[path = "../../../../shared/transport/cars.rs"]
mod cars;
mod city;
#[path = "../../../../shared/transport/fleet.rs"]
mod fleet;
mod fronts;
mod junctions;
mod map;
mod types;
const GROUND_Y: f32 = -0.05;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--region") {
        if let Err(err) = city::region::run() {
            eprintln!("Regional export failed: {err}");
            std::process::exit(1);
        }
    } else if std::env::args().nth(1).as_deref() == Some("--terrain") {
        sample_terrain();
    } else if std::env::args().nth(1).as_deref() == Some("--street-plan") {
        city::network::plan();
    } else if std::env::args().nth(1).as_deref() == Some("--network") {
        city::network::extract();
    } else if std::env::args().nth(1).as_deref() == Some("--railroads") {
        city::railroads::extract();
    } else if std::env::args().nth(1).as_deref() == Some("--roads") {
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

/// Stream requested windows of the final game surface. Reuse the game's
/// cached, graded corners across parcels, including shared edges.
fn sample_terrain() {
    use std::io::{BufRead, Write};
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for request in std::io::stdin().lock().lines() {
        let [x, z, w, h]: [i32; 4] = serde_json::from_str(&request.unwrap()).expect("expected [x,z,width,height]");
        assert!(w > 0 && h > 0 && [x, z, w - 1, h - 1].iter().all(|v| v % map::STEPS == 0));
        for j in z..z + h {
            for i in x..x + w {
                let y = map::ground(Vec2::new(i as f32, j as f32));
                assert!(y.is_finite());
                out.write_all(&y.to_le_bytes()).unwrap();
            }
        }
        for j in z / map::STEPS..(z + h - 1) / map::STEPS {
            for i in x / map::STEPS..(x + w - 1) / map::STEPS {
                out.write_all(&[u8::from(map::is_fine(glam::IVec2::new(i, j)))])
                    .unwrap();
            }
        }
        out.flush().unwrap();
    }
}
