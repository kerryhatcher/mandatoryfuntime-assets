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
