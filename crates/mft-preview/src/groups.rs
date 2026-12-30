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
    /// A requested subnode such as water is inside the GLB. Other selections
    /// have already been resolved to complete files by the group manifest.
    pub child: bool,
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
        // A street section used to be a single GLB. A request for its original
        // node still includes every fixture, even in a standalone section.
        let section = group.parcel.rsplit_once('/').and_then(|(scope, id)| {
            let kind = match scope.rsplit('/').next()? {
                "roads" => "road",
                "intersections" => "intersection",
                _ => return None,
            };
            Some(format!("{kind}-{id}"))
        });
        let whole = section.is_some() && node == section.as_deref();
        for member in group.members {
            let mut name = member.node;
            if name == "terrain"
                && group.parcel != root.parcel
                && let Some(site) = site
            {
                name = format!("{site}-terrain");
            }
            let child = node.is_some_and(|n| member.children.iter().any(|child| child == n));
            if !whole && !child && node.is_some_and(|n| n != name) {
                continue;
            }
            layout.parts.push(Placed {
                name,
                child,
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn street_section_includes_reused_lamps_and_each_lamp_is_selectable() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("scene.json");
        let parcel = "us/ga/bibb/roads/42";
        let member = |node: &str, asset: &str, x: i32| {
            json!({
                "parcel":parcel,"node":node,"asset":asset,
                "matrix":[[1,0,0,x],[0,1,0,0],[0,0,1,0],[0,0,0,1]]
            })
        };
        fs::write(&path,json!({
            "schema":"mft-group/1","kind":"parcel","parcel":parcel,"game_xz_origin":[0,0],
            "members":[member("road-42","road-42",0),member("road-42-lamp-01","lamp",4),member("road-42-lamp-02","lamp",8)]
        }).to_string())?;
        let mut file = Source {
            path,
            label: "scene".into(),
            _handle: None,
            parcel: None,
            catalog_exteriors: vec![],
            layout: Layout::default(),
            layers: vec![],
        };
        prepare(&mut file, Some("road-42"), None)?;
        assert_eq!(file.layout.parts.len(), 3);
        assert!(file.layout.parts.iter().all(|p| !p.child));
        prepare(&mut file, Some("road-42-lamp-02"), None)?;
        assert_eq!(file.layout.parts.len(), 1);
        let lamp = &file.layout.parts[0];
        assert!(lamp.path.ends_with("lamp.glb"));
        assert!((lamp.matrix.w.x - 8.).abs() < f32::EPSILON);
        assert!(prepare(&mut file, Some("road-4"), None).is_err());
        Ok(())
    }
}
