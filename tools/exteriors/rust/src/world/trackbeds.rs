//! The beds of railroads whose tracks were measured: a flat top at the height that `data/track-fixes.txt` gives, which runs into the ground
//! beside it, on a bank as in a cutting. The other tracks lie on the ground as it is.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};
use std::collections::HashMap;

use crate::GROUND_Y;

/// So far from the middle of the track the bed is flat, and so far it reaches: in between it runs into the ground.
const FLAT: f32 = 2.2;
const REACH: f32 = 4.2;
/// The stretches are kept by squares of this size.
const SQUARE: f32 = 50.0;

type Stretch = [Vec3; 2];

/// The middle of each track of the file, with the height of its bed.
pub fn tracks(fixes: &str) -> Vec<Vec<Vec3>> {
    fixes
        .lines()
        .filter_map(|line| line.strip_prefix("track "))
        .map(|line| {
            let numbers: Vec<f32> = line
                .split_whitespace()
                .map(|v| v.parse().unwrap_or_else(|_| panic!("bad number in: {line}")))
                .collect();
            numbers
                .chunks_exact(3)
                .map(|v| Vec3::new(v[0], v[1] + GROUND_Y, v[2]))
                .collect()
        })
        .collect()
}

fn by_square(tracks: &[Vec<Vec3>]) -> HashMap<IVec2, Vec<Stretch>> {
    let mut squares: HashMap<IVec2, Vec<Stretch>> = HashMap::new();
    for pair in tracks.iter().flat_map(|track| track.windows(2)) {
        let (a, b) = (pair[0].xz(), pair[1].xz());
        let (low, high) = (
            ((a.min(b) - REACH) / SQUARE).floor().as_ivec2(),
            ((a.max(b) + REACH) / SQUARE).floor().as_ivec2(),
        );
        for at in (low.x..=high.x).flat_map(|x| (low.y..=high.y).map(move |y| IVec2::new(x, y))) {
            squares.entry(at).or_default().push([pair[0], pair[1]]);
        }
    }
    squares
}

/// The height of the ground at a point of the ground grid, where a bed may lie.
pub fn level(p: Vec2, natural: f32) -> f32 {
    static BEDS: LazyLock<HashMap<IVec2, Vec<Stretch>>> =
        LazyLock::new(|| by_square(&tracks(include_str!("../../data/track-fixes.txt"))));
    level_by(&BEDS, p, natural)
}

fn level_by(beds: &HashMap<IVec2, Vec<Stretch>>, p: Vec2, natural: f32) -> f32 {
    let Some(near) = beds.get(&(p / SQUARE).floor().as_ivec2()) else {
        return natural;
    };
    let nearest = near
        .iter()
        .map(|[a, b]| {
            let along = (b - a).xz();
            let t = (p - a.xz()).dot(along) / along.length_squared().max(1e-6);
            // Past the end of a track is the bridge, or another track, and not its bed.
            let on = a.lerp(*b, t.clamp(0.0, 1.0));
            (p.distance(on.xz()), on.y)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match nearest {
        Some((far, bed)) if far < REACH => bed + (natural - bed) * ((far - FLAT) / (REACH - FLAT)).max(0.0),
        _ => natural,
    }
}
