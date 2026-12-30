//! Manifest-only discovery. Resolve members through the same pinned catalog.
use crate::{AssetClient, Error};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GroupKind {
    /// Each member is an independently downloadable GLB.
    Parcel,
    /// Each member is a parcel manifest.
    Intersection,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Member {
    pub parcel: String,
    pub asset: String,
    pub node: String,
    /// Row-major, local to parent, acting on column vectors in metres.
    pub matrix: [[f32; 4]; 4],
    /// Additional selectable nodes embedded in this GLB, such as water.
    #[serde(default)]
    pub children: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Group {
    schema: String,
    pub kind: GroupKind,
    pub parcel: String,
    pub game_xz_origin: [f32; 2],
    pub members: Vec<Member>,
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

impl Group {
    /// Read a local scene or intersection manifest.
    /// # Errors
    /// Rejects malformed manifests, duplicate nodes and unsafe path components.
    #[expect(
        clippy::float_cmp,
        reason = "affine matrix last row is a format invariant"
    )]
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let group: Self = serde_json::from_slice(bytes)?;
        let mut nodes = HashSet::new();
        if group.schema != "mft-group/1"
            || group.members.is_empty()
            || !group.parcel.split('/').all(identifier)
            || !group.game_xz_origin.iter().all(|n| n.is_finite())
        {
            return Err(Error::Invalid);
        }
        for m in &group.members {
            if !m.parcel.split('/').all(identifier)
                || !identifier(&m.asset)
                || !identifier(&m.node)
                || !nodes.insert(&m.node)
                || !m.matrix.iter().flatten().all(|n| n.is_finite())
                || m.matrix[3] != [0., 0., 0., 1.]
                || match group.kind {
                    GroupKind::Parcel => m.parcel != group.parcel,
                    GroupKind::Intersection => m.asset != "scene" || !m.children.is_empty(),
                }
            {
                return Err(Error::Invalid);
            }
        }
        Ok(group)
    }
}

impl AssetClient {
    /// Fetch only this group's manifest. Fetch members individually as needed.
    /// # Errors
    /// Returns fetch errors or rejects invalid manifests and missing or mistyped members.
    pub async fn group(&self, parcel: &str, id: &str) -> Result<Group, Error> {
        let file = self.fetch(parcel, id).await?;
        let group = Group::parse(&tokio::fs::read(file.path()).await?)?;
        if self.entry(&group.parcel, id)?.name() != self.entry(parcel, id)?.name() {
            return Err(Error::Invalid);
        }
        let format = match group.kind {
            GroupKind::Parcel => "glb",
            GroupKind::Intersection => "json",
        };
        for m in &group.members {
            if self.entry(&m.parcel, &m.asset)?.format != format {
                return Err(Error::Invalid);
            }
        }
        Ok(group)
    }
}
