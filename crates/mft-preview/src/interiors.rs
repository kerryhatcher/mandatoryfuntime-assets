//! Resolve optional geometry on the loading thread. Never fetch it on an ordinary open.
use crate::{Args, Source};
use anyhow::{Context, Result, ensure};
use mft_assets::{Asset, AssetClient, Interior, Options};
use std::{fs, path::PathBuf};

#[derive(Clone)]
pub struct Layer {
    pub link: Interior,
    pub path: PathBuf,
    _handle: Option<Asset>,
}

pub fn split_label(label: &str) -> (&str, &str) {
    let prefix = label
        .get(..10)
        .filter(|s| s.starts_with('Q') && s.ends_with('-'))
        .unwrap_or("");
    label.split_at(prefix.len())
}

// Classify shells from the manifest even when the optional GLBs are absent.
pub fn shells(file: &Source) -> (bool, Vec<String>) {
    let names = if file.parcel.is_some() {
        file.catalog_exteriors.clone()
    } else {
        match local(file) {
            Ok(layers) => layers.into_iter().map(|l| l.link.exterior).collect(),
            Err(err) => {
                log::warn!("Cannot identify optional shells for {}: {err}", file.label);
                vec![]
            }
        }
    };
    let (_, id) = split_label(&file.label);
    (names.iter().any(|name| name == id), names)
}

fn local(file: &Source) -> Result<Vec<Layer>> {
    let dir = file.path.parent().context("missing model directory")?;
    let (prefix, id) = split_label(&file.label);
    let index = dir.join(format!("{prefix}parcel-index.json"));
    if !index.is_file() {
        return Ok(vec![]);
    }
    let meta: serde_json::Value = serde_json::from_slice(&fs::read(index)?)?;
    let Some(data) = meta["interiors"].get(id) else {
        return Ok(vec![]);
    };
    let links: Vec<Interior> = serde_json::from_value(data.clone())?;
    links
        .into_iter()
        .map(|link| {
            let key = link
                .parcel
                .rsplit('/')
                .next()
                .context("missing parcel ID")?;
            for name in [key, link.asset.as_str()] {
                ensure!(
                    !name.is_empty()
                        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'),
                    "invalid interior ID"
                );
            }
            let name = format!("{}.glb", link.asset);
            let path = if meta["parcel"]["id"] == link.parcel {
                dir.join(format!("{prefix}{name}"))
            } else {
                let nested = dir.join(key).join(&name);
                if nested.is_file() {
                    nested
                } else {
                    dir.join(format!("{key}-{name}"))
                }
            };
            Ok(Layer {
                link,
                path,
                _handle: None,
            })
        })
        .collect()
}

pub fn enable(files: &mut [Source], args: &Args, node: Option<&str>) -> Result<()> {
    let mut found = false;
    for file in files {
        if let Some(catalog) = &args.catalog {
            let client = AssetClient::with_options(
                &fs::read(catalog)?,
                &args.cache,
                Options {
                    offline: args.offline,
                    ..Options::default()
                },
            )?;
            let rt = tokio::runtime::Runtime::new()?;
            let parcel = file.parcel.as_deref().context("missing parcel")?;
            for link in client.interiors(parcel, &file.label)? {
                if node.is_some_and(|id| id != link.exterior) {
                    continue;
                }
                let handle = rt.block_on(client.fetch(&link.parcel, &link.asset))?;
                file.layers.push(Layer {
                    link: link.clone(),
                    path: handle.path().into(),
                    _handle: Some(handle),
                });
            }
        } else {
            file.layers = local(file)?;
            file.layers
                .retain(|l| node.is_none_or(|id| id == l.link.exterior));
        }
        found |= !file.layers.is_empty();
    }
    ensure!(found, "No optional interiors in this selection");
    Ok(())
}
