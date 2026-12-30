//! Explicit, read-only overrides. Never index replacement names in the public search DB.
use anyhow::Result;
use mft_assets::{Asset, AssetClient, Options};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use tokio::runtime::Runtime;

#[derive(Deserialize)]
pub struct Names {
    schema: u8,
    parcel: String,
    pub name: String,
    pub address: String,
}

impl Names {
    pub fn read(path: &Path, parcel: &str) -> Option<Self> {
        let names: Self = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        (names.schema == 1
            && names.parcel == parcel
            && !names.name.trim().is_empty()
            && !names.address.trim().is_empty())
        .then_some(names)
    }
}

#[derive(Default)]
pub enum Appearance {
    #[default]
    Public,
    Plain,
    Directory(PathBuf),
    Catalog(Box<AssetClient>, Runtime),
}

static ACTIVE: OnceLock<Appearance> = OnceLock::new();

pub fn init(path: Option<&Path>, plain: bool, offline: bool) -> Result<()> {
    let mode = match path {
        None if plain => Appearance::Plain,
        None => Appearance::Public,
        Some(path) if path.is_file() => {
            // A private catalog and its cache live together, apart from the release cache.
            let cache = path.with_file_name(".mft-appearance-cache");
            let client = AssetClient::with_options(
                &fs::read(path)?,
                cache,
                Options {
                    offline,
                    ..Options::default()
                },
            )?;
            Appearance::Catalog(Box::new(client), Runtime::new()?)
        }
        Some(path) => Appearance::Directory(path.to_owned()),
    };
    ACTIVE
        .set(mode)
        .map_err(|_| anyhow::anyhow!("appearance already set"))
}

pub fn active() -> &'static Appearance {
    ACTIVE.get_or_init(Appearance::default)
}

impl Appearance {
    // Only canonical group IDs and the three known files may be looked up.
    fn file(&self, parcel: &str, slot: &str, handles: &mut Vec<Asset>) -> Option<PathBuf> {
        let ext = match slot {
            "names" => "json",
            "artwork" | "signage" => "glb",
            _ => return None,
        };
        if !parcel.split('/').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        }) {
            return None;
        }
        match self {
            Self::Directory(root) => {
                let file = root.join(parcel).join(format!("{slot}.{ext}"));
                file.is_file().then_some(file)
            }
            Self::Catalog(client, rt) => {
                let asset = rt.block_on(client.fetch_appearance(parcel, slot)).ok()??;
                let path = asset.path().to_owned();
                handles.push(asset);
                Some(path)
            }
            _ => None,
        }
    }

    pub fn names(&self, parcel: &str) -> Option<Names> {
        let mut handles = vec![];
        Names::read(&self.file(parcel, "names", &mut handles)?, parcel)
    }

    pub fn mesh(&self, parcel: &str, slot: &str, handles: &mut Vec<Asset>) -> Option<PathBuf> {
        if !matches!(slot, "artwork" | "signage") {
            return None;
        }
        let path = self.file(parcel, slot, handles)?;
        // Require a self-contained GLB with the expected root. No external URIs.
        let doc = gltf::Gltf::open(&path).ok()?;
        if doc.blob.is_none()
            || doc
                .buffers()
                .any(|b| !matches!(b.source(), gltf::buffer::Source::Bin))
            || doc
                .images()
                .any(|i| matches!(i.source(), gltf::image::Source::Uri { .. }))
            || !doc
                .nodes()
                .any(|n| n.name() == Some(slot) && n.mesh().is_some())
        {
            return None;
        }
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::borrow::Cow;

    #[test]
    fn only_the_matching_self_contained_mesh_replaces_a_layer() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let parcel = "us/ga/bibb/demo";
        let root = temp.path().join(parcel);
        fs::create_dir_all(&root)?;
        let json = serde_json::to_vec(&json!({
            "asset":{"version":"2.0"},
            "scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"name":"artwork","mesh":0}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
            "bufferViews":[{"buffer":0,"byteLength":36}],"buffers":[{"byteLength":36}]
        }))?;
        let bytes = gltf::binary::Glb {
            header: gltf::binary::Header {
                magic: *b"glTF",
                version: 2,
                length: 0,
            },
            json: Cow::Owned(json),
            bin: Some(Cow::Owned(
                [0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
                    .into_iter()
                    .flat_map(f32::to_le_bytes)
                    .collect(),
            )),
        }
        .to_vec()?;
        for slot in ["artwork", "signage", "exterior"] {
            fs::write(root.join(format!("{slot}.glb")), &bytes)?;
        }
        let layer = Appearance::Directory(temp.path().to_owned());
        let mut handles = Vec::new();
        assert_eq!(
            layer.mesh(parcel, "artwork", &mut handles),
            Some(root.join("artwork.glb"))
        );
        for id in ["exterior", "signage", "../demo/artwork"] {
            assert!(layer.mesh(parcel, id, &mut handles).is_none());
        }
        Ok(())
    }
}
