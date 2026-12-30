//! Resolve at most two levels. Filter on manifest node names before opening GLBs.
use crate::Source;
use anyhow::{Context, Result, ensure};
use mft_assets::{Asset, AssetClient, Group, GroupKind};
use std::{
    fs,
    path::{Path, PathBuf},
};
use three_d::{Mat4, Matrix, SquareMatrix};

#[derive(Clone)]
pub struct Placed {
    pub name: String,
    pub path: PathBuf,
    pub matrix: Mat4,
}

#[derive(Clone, Default)]
pub struct Layout {
    pub parts: Vec<Placed>,
    pub manifests: Vec<PathBuf>,
    handles: Vec<Asset>,
}

fn matrix(rows: [[f32; 4]; 4]) -> Mat4 {
    Mat4::from(rows).transpose()
}

fn read(path: &Path) -> Result<Group> {
    Group::parse(&fs::read(path).with_context(|| format!("opening {}", path.display()))?)
        .map_err(Into::into)
}

pub fn prepare(
    file: &mut Source,
    node: Option<&str>,
    catalog: Option<(&AssetClient, &tokio::runtime::Runtime)>,
) -> Result<()> {
    if file.path.extension().is_none_or(|ext| ext != "json") {
        return Ok(());
    }
    let root = read(&file.path)?;
    let dir = file.path.parent().context("missing manifest directory")?;
    let prefix = crate::interiors::split_label(&file.label).0;
    let mut layout = Layout::default();
    let mut locate = |parcel: &str, asset: &str, ext: &str| -> Result<PathBuf> {
        if let Some((client, rt)) = catalog {
            let handle = rt.block_on(client.fetch(parcel, asset))?;
            let path = handle.path().to_owned();
            layout.handles.push(handle);
            return Ok(path);
        }
        if parcel == root.parcel {
            return Ok(dir.join(format!("{prefix}{asset}.{ext}")));
        }
        let key = parcel.rsplit('/').next().context("missing parcel")?;
        let nested = dir.join(key).join(format!("{asset}.{ext}"));
        Ok(if nested.is_file() {
            nested
        } else {
            dir.join(format!("{key}-{asset}.{ext}"))
        })
    };
    let mut groups = vec![];
    if root.kind == GroupKind::Intersection {
        for member in &root.members {
            let path = locate(&member.parcel, &member.asset, "json")?;
            let group = read(&path)?;
            ensure!(
                group.kind == GroupKind::Parcel && group.parcel == member.parcel,
                "invalid parcel manifest {}",
                path.display()
            );
            layout.manifests.push(path);
            groups.push((group, matrix(member.matrix), Some(member.node.as_str())));
        }
    } else {
        groups.push((root.clone(), Mat4::identity(), None));
    }
    for (group, offset, site) in groups {
        for member in group.members {
            let mut name = member.node;
            if name == "terrain"
                && group.parcel != root.parcel
                && let Some(site) = site
            {
                name = format!("{site}-terrain");
            }
            if node.is_some_and(|n| n != name && !member.children.iter().any(|child| child == n)) {
                continue;
            }
            layout.parts.push(Placed {
                name,
                path: locate(&member.parcel, &member.asset, "glb")?,
                matrix: offset * matrix(member.matrix),
            });
        }
    }
    ensure!(
        !layout.parts.is_empty(),
        "no matching group members for {node:?}"
    );
    file.layout = layout;
    Ok(())
}
