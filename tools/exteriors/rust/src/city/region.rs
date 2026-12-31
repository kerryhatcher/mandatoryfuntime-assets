//! Static, public map geometry. Native squares keep the game's draw order even when
//! a consumer requests just one building. Distribution tiles are assembled in Python.
use super::*;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn owner(b: &MapBuilding) -> Option<(&'static str, &'static str)> {
    let detail = world::detail_of(b);
    let fronts = if b.kind != Kind::Tower && Vec2::from(b.outline[0]).length() < 1600. {
        fronts::of(&b.outline)
    } else {
        vec![]
    };
    let inside = triangulate(&b.outline).first().map(|tri| {
        let [a, b, c] = tri.map(|i| Vec2::from(b.outline[i]));
        (a + b + c) / 3.
    });
    for (&id, p) in parcels::NAMES.iter().zip(parcels::ALL) {
        if detail.zip(p.detail).is_some_and(|(a, b)| std::ptr::eq(a, b)) {
            return Some((id, "detail"));
        }
        if b.kind != Kind::Tower && p.also.iter().any(|&at| contains(&b.outline, at)) {
            return Some((id, "additional"));
        }
        if p.buildings
            .iter()
            .any(|built| inside.is_some_and(|q| contains(built.outline, q)))
        {
            return Some((id, "authored"));
        }
        if fronts.iter().any(|f| p.fronts.iter().any(|own| std::ptr::eq(*f, own))) {
            return Some((id, "front"));
        }
    }
    None
}

fn inventory() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut tiles: Vec<_> = MAP.tiles.keys().copied().collect();
    tiles.sort_by_key(|t| (t.x, t.y));
    for tile in tiles {
        for (i, b) in MAP.tile(tile).buildings.iter().enumerate() {
            writeln!(
                out,
                "{}",
                json!([b.source, tile.to_array(), i, b.outline, owner(b), world::is_replaced(b)])
            )?;
        }
    }
    Ok(out.flush()?)
}

// Adapted from the game's wall_colours. Never renumber buildings after filtering.
fn walls(tile: IVec2) -> Vec<Mat> {
    let brick = [
        Mat::RedBrick,
        Mat::TanBrick,
        Mat::Cream,
        Mat::Stone,
        Mat::RedBrick,
        Mat::Terracotta,
    ];
    let board = [
        Mat::Trim,
        Mat::Cream,
        Mat::Stone,
        Mat::TanBrick,
        Mat::Slate,
        Mat::RedBrick,
    ];
    let (mut last, mut fronted) = (Mat::RedBrick, false);
    MAP.tile(tile)
        .buildings
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let pick = (chance(tile, i as u32) * 6.) as usize % 6;
            let known = if b.kind == Kind::Tower {
                None
            } else {
                fronts::of(&b.outline).first().map(|front| front.wall)
            };
            fronted = known.is_some() || b.kind == Kind::Tower && fronted;
            last = match (b.kind, known) {
                (Kind::Tower, _) if fronted => last,
                (_, Some(mat)) => mat,
                _ if b.height > 25. => Mat::TowerWall,
                (Kind::Tower, _) => last,
                (Kind::House | Kind::Hipped, _) => board[pick],
                _ => brick[pick],
            };
            last
        })
        .collect()
}

fn surface(kind: &str) -> Result<(Mat, i32)> {
    Ok(match kind {
        "base" => (Mat::Lawn, -9),
        "paved" => (Mat::Concrete, -8),
        "dirt" => (Mat::Dirt, -7),
        "park" | "wood" | "grass" => (Mat::Lawn, -6),
        "water" | "pool" => (Mat::Water, -5),
        "lot" => (Mat::Asphalt, -4),
        _ => return Err("unknown ground class".into()),
    })
}

// The metre grid stores rounded centimetres. At a resolution transition the
// other mesh draws one straight edge, so use that edge for intermediate heights.
fn base_height(key: IVec2) -> f32 {
    let span = IVec2::splat(map::STEPS);
    let square = key.div_euclid(span);
    let offset = key - square * span;
    let step = match (offset.x, offset.y) {
        (0, 0) => None,
        (0, _) if !map::is_fine(square - IVec2::X) => Some(IVec2::Y),
        (_, 0) if !map::is_fine(square - IVec2::Y) => Some(IVec2::X),
        _ => None,
    };
    if let Some(axis) = step {
        let start = square.as_vec2() * map::CELL;
        let a = map::ground(start);
        let b = map::ground(start + axis.as_vec2() * map::CELL);
        a + (b - a) * offset.dot(axis) as f32 / map::STEPS as f32
    } else {
        map::ground(key.as_vec2() * map::FINE)
    }
}

// A shared indexed base grid avoids tessellating two enormous triangles per tile.
// Only cells crossing a cut need the general terrain polygon clipper.
fn ground(scene: &mut Scene, tile: IVec2) {
    let across = (map::TILE / map::CELL) as i32;
    let start = tile * across;
    let corner = start.as_vec2() * map::CELL;
    let rect = [corner.x, corner.y, corner.x + map::TILE, corner.y + map::TILE];
    let cuts: Vec<_> = world::cellars()
        .iter()
        .map(|c| bounds(&c.0))
        .filter(|&b| overlap(b, rect))
        .collect();
    let mut vertices = HashMap::new();
    for z in 0..across {
        for x in 0..across {
            let square = start + IVec2::new(x, z);
            let low = square.as_vec2() * map::CELL;
            let high = low + Vec2::splat(map::CELL);
            if cuts.iter().any(|&b| overlap(b, [low.x, low.y, high.x, high.y])) {
                scene.paint(
                    Mat::Lawn,
                    &[low.into(), [high.x, low.y], high.into(), [low.x, high.y]],
                    -9,
                );
                continue;
            }
            let steps = if map::is_fine(square) { map::STEPS } else { 1 };
            let batch = scene.mat(Mat::Lawn);
            let mut point = |i, j| {
                let key = square * map::STEPS + IVec2::new(i, j) * (map::STEPS / steps);
                *vertices.entry(key).or_insert_with(|| {
                    let p = key.as_vec2() * map::FINE;
                    batch.positions.push([p.x, base_height(key) - 0.09, p.y]);
                    batch.normals.push(map::ground_normal(p).into());
                    (batch.positions.len() - 1) as u32
                })
            };
            for j in 0..steps {
                for i in 0..steps {
                    let (a, b, c, d) = (point(i, j), point(i + 1, j), point(i, j + 1), point(i + 1, j + 1));
                    batch.indices.extend([a, c, b, b, c, d]);
                }
            }
        }
    }
}

fn render(mut out: impl Write, request: Value) -> Result<()> {
    let pair: [i32; 2] = serde_json::from_value(request["tile"].clone())?;
    if pair.iter().any(|v| !(-map::TILES..map::TILES).contains(v)) {
        return Err("outside native map".into());
    }
    let tile = IVec2::from(pair);
    let mut scene = for_tile(tile, Part::Contents);
    writeln!(out, "{{}}")?;
    if let Some(rows) = request.get("buildings") {
        let ids: Vec<(usize, String)> = serde_json::from_value(rows.clone())?;
        let mut wanted: HashMap<_, _> = ids.into_iter().collect();
        for (i, (b, mat)) in MAP.tile(tile).buildings.iter().zip(walls(tile)).enumerate() {
            // Keep consumes of the tile's random stream by earlier fronted buildings.
            let key = wanted.remove(&i);
            if key.is_none() && world::is_replaced(b) {
                continue;
            }
            scene.map_building(b, mat);
            let batches = std::mem::take(&mut scene.batches);
            if let Some(id) = key {
                layers::write_groups(&mut out, [(id, batches)]);
            }
            if wanted.is_empty() {
                break;
            }
        }
        if !wanted.is_empty() {
            return Err("unknown building index".into());
        }
    } else {
        if request["base"] == true {
            ground(&mut scene, tile);
            layers::write_groups(&mut out, [("base".to_string(), std::mem::take(&mut scene.batches))]);
        }
        type Area = (String, String, Vec<Vec<[f32; 2]>>);
        let areas: Vec<Area> = serde_json::from_value(request["areas"].clone())?;
        for (id, kind, parts) in areas {
            let (mat, layer) = surface(&kind)?;
            for ring in parts {
                if ring.len() < 3 || ring.iter().flatten().any(|v| !v.is_finite() || v.abs() > 10250.) {
                    return Err("bad polygon".into());
                }
                scene.paint(mat, &ring, layer);
            }
            layers::write_groups(&mut out, [(id, std::mem::take(&mut scene.batches))]);
        }
    }
    Ok(out.flush()?)
}

pub fn run() -> Result<()> {
    if std::env::args().nth(2).as_deref() == Some("inventory") {
        return inventory();
    }
    let dir = std::path::PathBuf::from(std::env::var_os("MFT_OUTPUT").ok_or("missing output directory")?);
    for (i, line) in io::stdin().lock().lines().enumerate() {
        let file = std::fs::File::create(dir.join(i.to_string()))?;
        render(io::BufWriter::new(file), serde_json::from_str(&line?)?)?;
        println!("{i}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metre_samples_meet_coarse_edges_at_the_north_boundary() {
        let mut scene = for_tile(IVec2::new(-1, -7), Part::Contents);
        ground(&mut scene, IVec2::new(-1, -7));
        let batch = scene.mat(Mat::Lawn);
        let sample = |x| batch.positions.iter().find(|p| p[0] == x && p[2] == -1750.).unwrap()[1];
        let (a, b) = (sample(-10.), sample(-5.));
        for i in 1..5 {
            let y = sample(-10. + i as f32);
            assert!((y - (a + (b - a) * i as f32 / 5.)).abs() < 0.001);
        }
    }

    #[test]
    fn invalid_batches_are_rejected() {
        for request in [
            json!({"tile":[41,0],"areas":[]}),
            json!({"tile":[0,0],"areas":[["x","ice",[]]]}),
            json!({}),
        ] {
            assert!(render(Vec::new(), request).is_err());
        }
    }

    #[test]
    fn cover_stays_below_walks_and_above_base() {
        for (kind, level) in [
            ("base", -9),
            ("paved", -8),
            ("dirt", -7),
            ("wood", -6),
            ("park", -6),
            ("grass", -6),
            ("water", -5),
            ("pool", -5),
            ("lot", -4),
        ] {
            assert_eq!(surface(kind).unwrap().1, level);
        }
    }
}
