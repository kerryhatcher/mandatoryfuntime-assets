//! Standalone street and junction builds, sharing the parcel terrain and materials.
use super::*;
use std::io::Write;

include!(concat!(env!("OUT_DIR"), "/streets.rs"));

pub fn extract() {
    let output = std::path::PathBuf::from(std::env::var_os("MFT_OUTPUT").unwrap());
    let selected: Vec<_> = std::env::args().skip(2).collect();
    for &(key, build) in STREETS {
        if !selected.is_empty() && !selected.iter().any(|s| s == key) {
            continue;
        }
        let mut scene = Scene {
            one_tile: true,
            fine: true,
            ..Scene::default()
        };
        build(&mut scene);
        write(&output, key, scene);
    }
}

/// Prefix placement IDs with their section so they remain unique in a tile.
pub(super) fn write(output: &std::path::Path, key: &str, scene: Scene) {
    let mut file = std::io::BufWriter::new(std::fs::File::create(output.join(key)).unwrap());
    let models: std::collections::BTreeMap<_, _> = scene
        .instances
        .iter()
        .map(|(id, model, _)| (format!("{key}-{id}"), model))
        .collect();
    writeln!(file, "{}", serde_json::json!({"module":key,"shared_models":models})).unwrap();
    let groups = std::iter::once((key.to_owned(), scene.batches))
        .chain(scene.instances.into_iter().map(|(id, _, b)| (format!("{key}-{id}"), b)));
    layers::write_groups(&mut file, groups);
    file.flush().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashSet, path::Path};

    #[test]
    fn poplar_edges_join_both_junction_meshes_in_three_dimensions() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let read = |name: &str| -> serde_json::Value {
            serde_json::from_slice(&std::fs::read(root.join(name)).unwrap()).unwrap()
        };
        let network = read("roads/us/ga/bibb/poplar.json");
        let mut surfaces = HashMap::new();
        for &(name, build) in STREETS {
            let mut scene = Scene {
                one_tile: true,
                fine: true,
                ..Scene::default()
            };
            build(&mut scene);
            let points: HashSet<_> = scene
                .batches
                .iter()
                .filter(|((_, mat), _)| *mat == Mat::Asphalt)
                .flat_map(|(_, batch)| &batch.positions)
                .map(|p| p.map(|v| (v * 1000.).round() as i32))
                .collect();
            assert!(!points.is_empty(), "{name} has no asphalt");
            surfaces.insert(name, points);
        }
        for edge in network["edges"].as_array().unwrap() {
            let meta = read(&format!("roads/us/ga/bibb/{edge}/manifest.json"));
            let road = &surfaces[format!("road-{edge}").as_str()];
            for node in [&meta["tnidf"], &meta["tnidt"]] {
                let junction = &surfaces[format!("intersection-{node}").as_str()];
                assert!(
                    road.intersection(junction).take(2).count() == 2,
                    "Open seam between edge {edge} and node {node}"
                );
            }
        }
    }
}
