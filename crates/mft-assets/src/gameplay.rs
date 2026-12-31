//! Optional public gameplay recipes. Coordinates are absolute game metres, Y up.
use crate::{AssetClient, Error};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;

pub type Plan = Vec<[f32; 2]>;

#[derive(Debug, Deserialize)]
pub struct Floor {
    pub plan: Plan,
    pub at: [f32; 3],
    pub slope: [f32; 2],
    pub thick: f32,
}

impl Floor {
    /// Top of the slab on its plane. Check the plan before using this height.
    #[must_use]
    pub fn height(&self, [x, z]: [f32; 2]) -> f32 {
        self.at[1] + (self.slope[0] * (x - self.at[0]) + self.slope[1] * (z - self.at[2]))
    }
}

#[derive(Debug, Deserialize)]
pub struct Wall {
    pub plan: Plan,
    pub low: f32,
    pub high: f32,
}

#[derive(Debug, Deserialize)]
pub struct Door {
    pub id: String,
    pub label: String,
    pub hinge: [f32; 3],
    pub along: [f32; 2],
    pub into: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub paint: String,
    pub panes: u32,
    pub open: bool,
    pub motion: String,
    pub swing_rad: f32,
    pub ease_per_s: f32,
    pub thickness: f32,
    pub closed_blocks: String,
    pub feet_tolerance: f32,
}

impl Door {
    /// Closed leaf segment at this storey. Pass the current game state.
    #[must_use]
    pub fn obstacle(&self, open: bool, feet: f32) -> Option<[[f32; 2]; 2]> {
        let [x, y, z] = self.hinge;
        (!open && (y - feet).abs() < self.feet_tolerance).then_some([
            [x, z],
            [
                x + self.along[0] * self.width,
                z + self.along[1] * self.width,
            ],
        ])
    }
}

#[derive(Debug, Deserialize)]
pub struct Surface {
    pub kind: String,
    pub first: usize,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub struct Ground {
    pub asset: String,
    pub first_xz: [i32; 2],
    pub step: u32,
    pub diagonal: String,
    pub nodata: i32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Light {
    Lamp {
        lamp: usize,
        srgb: [f32; 3],
        when: String,
        within: f32,
    },
    Window {
        at: [f32; 3],
        out: [f32; 3],
        size: [f32; 3],
        srgb: [f32; 3],
        strength: f32,
        when: String,
        paint: String,
    },
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Motion {
    Water {
        group: String,
        flow: Plan,
        speed: f32,
        #[serde(flatten)]
        parameters: serde_json::Map<String, Value>,
    },
    /// Leave the original GLB visible for unrecognized motion.
    #[serde(other)]
    Static,
}

#[derive(Debug, Deserialize)]
pub struct Gameplay {
    schema: String,
    units: String,
    axes: String,
    pub parcel: String,
    pub origin_game_xz: [f32; 2],
    pub area: [f32; 4],
    pub ground: Ground,
    pub solids: Vec<Plan>,
    pub floors: Vec<Floor>,
    pub walls: Vec<Wall>,
    pub doors: Vec<Door>,
    pub cellars: Vec<(Plan, f32)>,
    pub lamps: Vec<([f32; 3], f32, f32)>,
    pub tops: Vec<(Plan, f32)>,
    pub surfaces: Vec<Surface>,
    pub lights: Vec<Light>,
    pub motions: Vec<Motion>,
    pub paths: Vec<Plan>,
    pub grades: Vec<Value>,
    pub missing: Vec<String>,
}

fn near(values: &[f32]) -> bool {
    values.iter().all(|n| n.abs() < 100_000.)
}
fn plan(points: &[[f32; 2]]) -> bool {
    points.len() >= 3 && points.iter().all(|p| near(p))
}

impl Gameplay {
    /// Read the JSON sidecar before handing its geometry to the game.
    /// # Errors
    /// Rejects incompatible coordinates, malformed plans and dangling references.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let data: Self = serde_json::from_slice(bytes)?;
        let [x, z, right, bottom] = data.area;
        let mut ids = HashSet::new();
        let unit = |[a, b]: [f32; 2]| (0.99..1.01).contains(&a.hypot(b));
        if data.schema != "mft-gameplay/1"
            || data.units != "m"
            || data.axes != "Y-up"
            || data.parcel.is_empty()
            || !near(&data.origin_game_xz)
            || !near(&data.area)
            || x > right
            || z > bottom
            || data.ground.asset != "game-height"
            || data.ground.step != 1
            || data.ground.diagonal != "right-down"
        {
            return Err(Error::Invalid);
        }
        let floor_ok = |f: &Floor| {
            plan(&f.plan) && near(&f.at) && near(&f.slope) && near(&[f.thick]) && f.thick >= 0.
        };
        let wall_ok = |w: &Wall| plan(&w.plan) && near(&[w.low, w.high]) && w.low <= w.high;
        if !data.solids.iter().all(|p| plan(p))
            || !data.floors.iter().all(floor_ok)
            || !data.walls.iter().all(wall_ok)
            || !data
                .cellars
                .iter()
                .chain(&data.tops)
                .all(|(p, y)| plan(p) && near(&[*y]))
            || !data
                .lamps
                .iter()
                .all(|(at, l, r)| near(at) && l.is_finite() && near(&[*r]))
            || !data
                .paths
                .iter()
                .all(|p| p.len() >= 2 && p.iter().all(|v| near(v)))
        {
            return Err(Error::Invalid);
        }
        for d in &data.doors {
            let sizes = [
                d.width,
                d.height,
                d.swing_rad,
                d.ease_per_s,
                d.thickness,
                d.feet_tolerance,
            ];
            if d.id.is_empty()
                || !ids.insert(&d.id)
                || !near(&d.hinge)
                || !unit(d.along)
                || !unit(d.into)
                || !near(&sizes)
                || sizes.iter().any(|n| *n <= 0.)
                || d.motion != "hinge"
                || d.closed_blocks != "passage"
            {
                return Err(Error::Invalid);
            }
        }
        for s in &data.surfaces {
            let end = s.first.checked_add(s.count).ok_or(Error::Invalid)?;
            if s.count == 0 || end > data.floors.len() {
                return Err(Error::Invalid);
            }
        }
        for light in &data.lights {
            let valid = match light {
                Light::Lamp {
                    lamp, srgb, within, ..
                } => *lamp < data.lamps.len() && near(srgb) && near(&[*within]),
                Light::Window {
                    at,
                    out,
                    size,
                    srgb,
                    strength,
                    ..
                } => near(at) && near(out) && near(size) && near(srgb) && near(&[*strength]),
                Light::Unknown => true,
            };
            if !valid {
                return Err(Error::Invalid);
            }
        }
        for motion in &data.motions {
            if let Motion::Water { flow, speed, .. } = motion
                && (flow.len() < 2 || !flow.iter().all(|p| near(p)) || !speed.is_finite())
            {
                return Err(Error::Invalid);
            }
        }
        Ok(data)
    }
}

impl AssetClient {
    /// Load optional gameplay for a canonical parcel ID using the verified cache.
    /// Older parcels have no sidecar and return `None`.
    /// # Errors
    /// Unknown parcel, failed download, invalid JSON or mismatched parcel.
    pub async fn gameplay(&self, parcel: &str) -> Result<Option<Gameplay>, Error> {
        let site = self
            .catalog
            .parcels
            .get(parcel)
            .ok_or_else(|| Error::Missing(parcel.into()))?;
        let Some(entry) = site.assets.get("gameplay") else {
            return Ok(None);
        };
        if entry.format != "json"
            || site
                .assets
                .get("game-height")
                .is_none_or(|e| e.format != "tif")
        {
            return Err(Error::Invalid);
        }
        let file = self.fetch(parcel, "gameplay").await?;
        let data = Gameplay::parse(&tokio::fs::read(file.path()).await?)?;
        if data.parcel != parcel {
            return Err(Error::Invalid);
        }
        Ok(Some(data))
    }
}
