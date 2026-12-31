//! The same checkout indexes, wiki fields and county outlines used by web/src/map-data.js.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{fs, path::Path};
use three_d::egui::{Pos2, Rect, pos2};

use crate::{parcels, wiki};

pub(super) struct Place {
    pub id: String,
    pub title: String,
    pub address: String,
    pub search: String,
    pub bounds: Rect,
    pub authored: bool,
    pub rings: Vec<Vec<Pos2>>,
}

impl Place {
    pub fn short(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }
}

pub(super) fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

// Project in f64 before converting to screen precision. Match tools/exteriors/export.py.
#[allow(clippy::cast_possible_truncation)]
fn project([lon, lat]: [f64; 2]) -> Pos2 {
    pos2(
        ((lon + 83.628_233_70) * 111_320. * 32.8372_f64.to_radians().cos()) as f32,
        ((32.837_794_50 - lat) * 110_900.) as f32,
    )
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum Geometry {
    Feature {
        geometry: Box<Geometry>,
    },
    FeatureCollection {
        features: Vec<Feature>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<[f64; 2]>>>,
    },
    Polygon {
        coordinates: Vec<Vec<[f64; 2]>>,
    },
}

#[derive(Deserialize)]
struct Feature {
    geometry: Geometry,
}

impl Geometry {
    fn outlines(self) -> Vec<Vec<Pos2>> {
        match self {
            Self::Feature { geometry } => geometry.outlines(),
            Self::FeatureCollection { features } => features
                .into_iter()
                .flat_map(|f| f.geometry.outlines())
                .collect(),
            Self::MultiPolygon { coordinates } => coordinates
                .into_iter()
                .flatten()
                .map(|r| r.into_iter().map(project).collect())
                .collect(),
            Self::Polygon { coordinates } => coordinates
                .into_iter()
                .map(|r| r.into_iter().map(project).collect())
                .collect(),
        }
    }
}

#[derive(Deserialize)]
struct Index {
    parcel: Identity,
    bounds: [f64; 4],
}

#[derive(Deserialize)]
struct Identity {
    site_boundary: Option<String>,
    id: String,
}

pub(super) fn places(root: &Path) -> Result<Vec<Place>> {
    let mut files = vec![];
    parcels::discover(root, &mut files)
        .context("Run just preview in the assets checkout or supply a GLB or --parcel")?;
    let mut places = Vec::new();
    for index in files {
        let Index {
            parcel: Identity { id, site_boundary },
            bounds: [w, s, e, n],
        } = serde_json::from_slice(&fs::read(&index)?)?;
        let dir = index.parent().context("missing parcel directory")?;
        ensure!(
            dir.strip_prefix(root)?.to_string_lossy().replace('\\', "/") == id
                && -180. <= w
                && w < e
                && e <= 180.
                && -90. <= s
                && s < n
                && n <= 90.,
            "Invalid parcel index at {}",
            index.display()
        );
        let text = fs::read_to_string(dir.join("wiki.md"))?.replace("\r\n", "\n");
        let (mut article, _) = wiki::parse(&text, &id)?;
        // Never issue hundreds of requests just to open the picker.
        let replacement = match crate::appearance::active() {
            mode @ crate::appearance::Appearance::Directory(_) => mode.names(&id),
            _ => None,
        };
        if let Some(names) =
            replacement.or_else(|| crate::appearance::Names::read(&dir.join("names.json"), &id))
        {
            article.title = names.name;
            article.address = names.address;
        }
        let search = [id.as_str(), &article.title, &article.address]
            .into_iter()
            .chain(article.aliases.iter().map(String::as_str))
            .map(normalize)
            .collect::<Vec<_>>()
            .join(" ");
        let authored = site_boundary.is_some();
        let geo = dir.join(if authored {
            "site-boundary.geojson"
        } else {
            "parcel.geojson"
        });
        ensure!(!authored || geo.is_file(), "Missing {}", geo.display());
        let rings = if geo.is_file() {
            serde_json::from_slice::<Geometry>(&fs::read(geo)?)?.outlines()
        } else {
            vec![]
        };
        places.push(Place {
            id,
            title: article.title,
            address: article.address,
            search,
            bounds: Rect::from_min_max(project([w, n]), project([e, s])),
            authored,
            rings,
        });
    }
    ensure!(
        !places.is_empty(),
        "No parcel indexes found in {}",
        root.display()
    );
    places.sort_by_cached_key(|p| (p.rings.is_empty(), p.title.to_lowercase(), p.id.clone()));
    Ok(places)
}

pub(super) struct Street {
    pub bounds: Rect,
    pub width: f32,
    pub points: Vec<Pos2>,
}

// Use the local OSM road centerlines as a backdrop without a tile service.
pub(super) fn streets(dir: &Path) -> Result<Vec<Street>> {
    let mut streets = vec![];
    if !dir.is_dir() {
        return Ok(streets);
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "txt") {
            continue;
        }
        for line in fs::read_to_string(path)?
            .lines()
            .filter_map(|s| s.strip_prefix("road "))
        {
            let mut fields = line.split_whitespace();
            let width = fields.next().context("missing width")?.parse()?;
            let mut coords = fields.skip(2);
            let mut points = vec![];
            while let (Some(x), Some(z)) = (coords.next(), coords.next()) {
                let a = x.parse::<f32>()? - 3.1;
                let b = z.parse::<f32>()? + 3.1;
                points.push(pos2(
                    a * 0.814_233 - b * 0.580_538_2,
                    a * 0.580_538_2 + b * 0.814_233,
                ));
            }
            streets.push(Street {
                bounds: Rect::from_points(&points),
                width,
                points,
            });
        }
    }
    Ok(streets)
}

/// Regional tile outlines use the same fitted rotation as the street backdrop.
pub(super) fn regions(root: &Path, layer: &str) -> Result<Vec<Place>> {
    let path = root.join(layer).join("us/ga/bibb/index.json");
    if !path.exists() {
        return Ok(vec![]);
    }
    let data: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    let mut places = vec![];
    for (id, meta) in data["tiles"].as_object().context("regional tile index")? {
        let count = meta["active"].as_u64().context("regional record count")?;
        if layer == "buildings" && count == 0 {
            continue;
        }
        let (x, z) = id
            .split_once("-x")
            .and_then(|(_, v)| v.split_once("-z"))
            .context("tile coordinates")?;
        let (left, top) = (x.parse::<f32>()? * 1000., z.parse::<f32>()? * 1000.);
        let point = |x: f32, z: f32| {
            let (east, south) = (
                x.clamp(-10250., 10250.) - 3.1,
                z.clamp(-10250., 10250.) + 3.1,
            );
            pos2(
                east * 0.814_233 - south * 0.580_538_2,
                east * 0.580_538_2 + south * 0.814_233,
            )
        };
        let ring = vec![
            point(left, top),
            point(left + 1000., top),
            point(left + 1000., top + 1000.),
            point(left, top + 1000.),
            point(left, top),
        ];
        let noun = if layer == "buildings" {
            "buildings"
        } else {
            "cover polygons"
        };
        places.push(Place {
            id: id.clone(),
            title: id.clone(),
            address: format!("{count} {noun}"),
            search: normalize(id),
            bounds: Rect::from_points(&ring),
            authored: true,
            rings: vec![ring],
        });
    }
    Ok(places)
}
