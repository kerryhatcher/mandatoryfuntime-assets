//! Street-specific map assembly from the pinned game. The parcel MAP stays unchanged.
use super::*;
use crate::{batch::contains, junctions::Junctions};
const STEP: f32 = 0.7;

pub fn build() -> Map {
    let mut map = parse(parts::MAP);
    let guessed = |lamp: &[f32; 2]| !crate::city::street_lights::takes(*lamp);
    map.tiles.values_mut().for_each(|tile| tile.lamps.retain(guessed));
    correct_roads(&mut map, include_str!("../../data/road-fixes.txt"));
    let bridges = parse(&[include_str!("../../data/bridges.txt")]);
    (map.bridges, map.piers) = (bridges.bridges, bridges.piers);
    correct_decks(&mut map.bridges, include_str!("../../data/road-fixes.txt"));
    map.bridges.retain(|b| b.deck == Deck::Road);
    for b in &mut map.bridges {
        if b.line[0]
            .midpoint(*b.line.last().unwrap())
            .xz()
            .distance(vec2(1937.72, -1873.37))
            < 20.
        {
            for p in &mut b.line {
                p.y = -4.15;
            }
        }
    }
    reach_the_banks(&mut map);
    let traced = [
        include_str!("../../data/streets/x-2500_z-2500.txt"),
        include_str!("../../data/streets/x-2500_z0.txt"),
        include_str!("../../data/streets/x0_z-2500.txt"),
        include_str!("../../data/streets/x0_z0.txt"),
    ];
    for (at, mut streets) in parse(&traced).tiles {
        streets.lamps.retain(guessed);
        let tile = map.tiles.entry(at).or_default();
        tile.surfaces = streets.surfaces;
        tile.stripes = streets.stripes;
        tile.cars.append(&mut streets.cars);
        tile.lamps.append(&mut streets.lamps);
    }
    round_corners(&mut map);
    for (at, mut own) in parse(&[include_str!("../../data/hydrants.txt")]).tiles {
        map.tiles.entry(at).or_default().hydrants.append(&mut own.hydrants);
    }

    clear_roads_and_buildings(&mut map);
    map
}
/// Runs the bridges over the streets of `world::roadbeds` straight on to the bank. OpenStreetMap ends some at the edge of the
/// street, or in it. The tracks on the ground begin where the bridge ends.
fn reach_the_banks(map: &mut Map) {
    const FURTHEST: f32 = 15.0;
    let mut moved = Vec::new();
    for bridge in &mut map.bridges {
        for _ in 0..2 {
            // The first end, and then the other.
            bridge.line.reverse();
            let (end, inner) = (bridge.line[0], bridge.line[1]);
            if !world::roadbeds::beside(end.xz()) || ground(end.xz()) > end.y - STEP {
                continue;
            }
            let on = (end - inner).xz().normalize();
            let mut ahead = (1..=(FURTHEST * 10.0) as i32).map(|k| end.xz() + on * k as f32 / 10.0);
            if let Some(bank) = ahead.find(|&p| ground(p) > end.y - 0.3) {
                bridge.line.insert(0, Vec3::new(bank.x, end.y, bank.y));
                bridge.bounds = [
                    bridge.bounds[0].min(bank - bridge.width),
                    bridge.bounds[1].max(bank + bridge.width),
                ];
                moved.push((end.xz(), bank));
            }
        }
    }
    for rail in map.tiles.values_mut().flat_map(|tile| &mut tile.rails) {
        for i in [0, rail.len() - 1] {
            if let Some((_, bank)) = moved.iter().find(|(end, _)| end.distance(rail[i].into()) < 0.5) {
                rail[i] = (*bank).into();
            }
        }
    }
}
/// Whether `p` is on the roadway, mapped or traced.
fn on_roadway(map: &Map, p: Vec2) -> bool {
    around(tile_of(p)).map(|tile| map.tile(tile)).any(|tile| {
        tile.roads.iter().any(|road| over(p, &road.points, road.width))
            || tile
                .surfaces
                .iter()
                .any(|(mat, _, outline)| *mat == Mat::Asphalt && contains(outline, p))
            || tile.corners.iter().any(|corner| contains(&corner.asphalt, p))
    })
}

/// Gives bridges the width that was measured and the deck that the survey cut out, and adds those that it lacks. A width has the ends of the bridge as they are in `data/bridges.txt`.
fn correct_decks(bridges: &mut Vec<Bridge>, fixes: &str) {
    let widths: HashMap<[u32; 4], f32> = fixes
        .lines()
        .filter_map(|line| line.strip_prefix("width "))
        .map(|line| {
            line.split_whitespace()
                .map(|v| v.parse::<f32>().unwrap())
                .collect::<Vec<_>>()
        })
        .map(|v| ([v[1], v[2], v[3], v[4]].map(f32::to_bits), v[0]))
        .collect();
    let decks: Vec<[f32; 8]> = fixes
        .lines()
        .filter_map(|line| line.strip_prefix("deck "))
        .map(|line| {
            line.split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<f32>>()
                .try_into()
                .expect("a deck has eight numbers")
        })
        .collect();
    for bridge in bridges.iter_mut() {
        let (first, last) = (bridge.line[0], bridge.line[bridge.line.len() - 1]);
        if let Some(&width) = widths.get(&[first.x, first.z, last.x, last.z].map(f32::to_bits)) {
            bridge.width = width;
        }
        for v in &decks {
            straighten(bridge, v);
        }
    }
    let built: Vec<String> = fixes
        .lines()
        .filter_map(|line| line.strip_prefix("built "))
        .map(|rest| format!("bridge road {rest}"))
        .collect();
    bridges.append(&mut parse(&built.iter().map(String::as_str).collect::<Vec<_>>()).bridges);
}

/// Lets a bridge begin elsewhere than in `data/bridges.txt`, and run straight from there to one of its points. `v` has the end as
/// it is in that file, where the deck really begins, with its height, and the point up to which it is straight, with its height.
fn straighten(bridge: &mut Bridge, v: &[f32; 8]) {
    let (was, start, to) = (
        Vec2::new(v[0], v[1]),
        Vec3::new(v[2], v[3] + GROUND_Y, v[4]),
        Vec3::new(v[5], v[6] + GROUND_Y, v[7]),
    );
    let back = bridge.line.last().is_some_and(|p| p.xz() == was);
    if !back && bridge.line[0].xz() != was {
        return;
    }
    if back {
        bridge.line.reverse();
    }
    let Some(k) = bridge.line.iter().position(|p| p.xz() == to.xz()) else {
        panic!("a deck has no point at {to}")
    };
    bridge.line.insert(0, start);
    let along: Vec<f32> = bridge.line[..=k + 1]
        .iter()
        .scan((start.xz(), 0.0), |(last, far), p| {
            (*far, *last) = (*far + last.distance(p.xz()), p.xz());
            Some(*far)
        })
        .collect();
    for (p, far) in bridge.line.iter_mut().zip(&along) {
        p.y = start.y + (to.y - start.y) * far / along[k + 1];
    }
    if back {
        bridge.line.reverse();
    }
    bridge.bounds = [
        bridge.bounds[0].min(start.xz() - bridge.width),
        bridge.bounds[1].max(start.xz() + bridge.width),
    ];
}

/// Whether `p` is on a roadway. Bridges are not counted.
pub fn on_road(p: Vec2) -> bool {
    on_roadway(&MAP, p)
}

/// Moves a hydrant or lamp that the map would put in a road, or in a building, to the nearest spot
/// that is clear of both. The places recorded and the map's kerbs do not quite agree, and no
/// hydrant may be left out.
fn clear_roads_and_buildings(map: &mut Map) {
    let free = |map: &Map, p: Vec2| {
        !on_roadway(map, p)
            && !around(tile_of(p)).any(|near| map.tile(near).buildings.iter().any(|b| contains(&b.outline, p)))
    };
    let nearest_free = |map: &Map, p: Vec2| {
        let rings = (0..=60).map(|ring| ring as f32 * 0.25);
        let spots =
            rings.flat_map(|r| (0..32).map(move |i| p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 32.0) * r));
        spots.into_iter().find(|&spot| free(map, spot)).unwrap_or(p)
    };
    // In the same order each time, so that the same places come out.
    let mut hydrants: Vec<Hydrant> = map
        .tiles
        .values_mut()
        .flat_map(|tile| tile.hydrants.drain(..))
        .collect();
    hydrants.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]).then(a.at[1].total_cmp(&b.at[1])));
    for hydrant in hydrants {
        let at = nearest_free(map, hydrant.at.into());
        map.tiles.entry(tile_of(at)).or_default().hydrants.push(Hydrant {
            at: at.into(),
            ..hydrant
        });
    }
    let mut lamps: Vec<[f32; 2]> = map.tiles.values_mut().flat_map(|tile| tile.lamps.drain(..)).collect();
    lamps.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    for lamp in lamps
        .into_iter()
        .filter(|&lamp| !crate::city::devices::unlit(lamp.into()))
    {
        let p = Vec2::from(lamp);
        let at = if on_roadway(map, p) { nearest_free(map, p) } else { p };
        map.tiles.entry(tile_of(at)).or_default().lamps.push(at.into());
    }
    // The real ones are clear of the roads in their file, but not of the corners that are rounded here.
    for (n, p) in crate::city::street_lights::places().map(Vec2::from).enumerate() {
        let at = if on_roadway(map, p) { nearest_free(map, p) } else { p };
        map.listed.insert(at.to_array().map(f32::to_bits), n);
        map.tiles.entry(tile_of(at)).or_default().lamps.push(at.into());
    }
}

/// Rounds off the kerbs where roads meet. A corner that would run into a building or a measured pole stays square,
/// and a lamp or tree on one moves back onto the pavement.
fn round_corners(map: &mut Map) {
    // In the same order each time, so that the same corners come out.
    let mut tiles: Vec<IVec2> = map.tiles.keys().copied().collect();
    tiles.sort_by_key(|t| (t.x, t.y));
    let corners = Junctions::new(tiles.iter().flat_map(|t| &map.tiles[t].roads)).corners(|_| true);
    let in_road = |map: &Map, p: Vec2| {
        around(tile_of(p))
            .flat_map(|near| &map.tile(near).roads)
            .any(|road| over(p, &road.points, road.width))
    };
    let poles: Vec<Vec2> = crate::city::devices::measured_poles()
        .into_iter()
        .filter(|&p| !in_road(map, p))
        .collect();
    for corner in corners {
        let tile = tile_of(corner.at);
        let taken = poles.iter().any(|&p| contains(&corner.asphalt, p))
            || around(tile).any(|near| map.tile(near).buildings.iter().any(|b| corner.hits(&b.outline)));
        if !taken {
            map.tiles.entry(tile).or_default().corners.push(corner);
        }
    }
    // Where each lamp and tree can stay: where it is, or back off the corner it is on, or nowhere if that
    // puts it in a road or on another corner.
    let place = |map: &Map, p: Vec2| {
        let corner_at = |p: Vec2| {
            around(tile_of(p))
                .flat_map(|near| &map.tile(near).corners)
                .find(|c| contains(&c.asphalt, p))
        };
        let Some(corner) = corner_at(p) else { return Some(p) };
        let back = corner.centre + (p - corner.centre).normalize_or_zero() * (corner.radius - 0.7);
        let in_road = around(tile_of(back))
            .flat_map(|near| &map.tile(near).roads)
            .any(|road| over(back, &road.points, road.width));
        (!in_road && corner_at(back).is_none()).then_some(back)
    };
    for tile in tiles {
        let lamps = map
            .tile(tile)
            .lamps
            .iter()
            .filter_map(|&p| place(map, p.into()))
            .map(Into::into)
            .collect();
        let trees = map
            .tile(tile)
            .trees
            .iter()
            .filter_map(|&t| place(map, t.at.into()).map(|at| Tree { at: at.into(), ..t }))
            .collect();
        let tile = map.tiles.entry(tile).or_default();
        (tile.lamps, tile.trees) = (lamps, trees);
    }
}
