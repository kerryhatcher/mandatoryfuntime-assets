//! The court at the end of the pool with its grills, the lawn behind the fence, and the beds along the building.

use super::*;
use crate::city::world::outdoors::{self, shrub};

const GROUND: f32 = -5.4;
const WALK: [f32; 4] = [-1.9, -2.75, 29.3, -1.5];
const COURT: [f32; 4] = [29.3, -11.6, 35.4, -0.1];
const SIDE_PATH: [f32; 4] = [35.4, -9.5, 64.5, -8.0];
const BY_CARS: [f32; 4] = [-0.5, DEEP + 0.1, 64.8, DEEP + 1.6];
const LAWN: [f32; 4] = [36.8, -7.9, 63.9, -1.5];
const BEDS: [[f32; 4]; 3] = [
    [0.1, -1.45, 29.2, -0.1],
    [35.4, -7.9, 36.8, -0.1],
    [36.8, -1.45, 63.9, -0.1],
];
/// Clipped hedges along the bays, and the one behind the grills.
const HEDGES: [[f32; 4]; 7] = [
    [3.3, -1.1, 8.4, -0.5],
    [12.4, -1.1, 17.5, -0.5],
    [21.6, -1.1, 26.6, -0.5],
    [37.0, -1.1, 38.3, -0.5],
    [42.2, -1.1, 47.3, -0.5],
    [51.4, -1.1, 60.2, -0.5],
    [35.5, -7.4, 36.1, -0.7],
];
const CONES: [f32; 9] = [8.75, 12.05, 17.9, 21.25, 27.0, 38.65, 41.85, 47.7, 51.05];
/// The fence between the court and the lawn. The gate at its west end stands open.
const FENCE: [[f32; 2]; 2] = [[36.5, -7.7], [36.5, -0.15]];
const GRILLS: [f32; 2] = [-5.7, -3.4];

pub fn ground(s: &mut Scene, tile: IVec2) {
    for r in [WALK, COURT, SIDE_PATH, BY_CARS] {
        s.lay(tile, Mat::Concrete, &SITE.plan(r), 2);
    }
    s.lay(tile, Mat::Lawn, &SITE.plan(LAWN), 2);
    for r in BEDS {
        s.lay(tile, Mat::Mulch, &SITE.plan(r), 2);
    }
    // Strips of dark pavers across the court.
    for i in 0..5 {
        let v = -2.4 - 1.75 * i as f32;
        s.lay(tile, Mat::Asphalt, &SITE.plan([29.9, v - 0.18, 34.4, v + 0.18]), 3);
    }
}

pub fn build(m: &mut Model) {
    for r in HEDGES {
        firm(m, Mat::DarkLeaf, r, [GROUND - 0.3, GROUND + 0.55]);
    }
    for v in GRILLS {
        let u = 34.8;
        firm(
            m,
            Mat::Steel,
            [u - 0.06, v - 0.06, u + 0.06, v + 0.06],
            [GROUND - 0.1, GROUND + 0.75],
        );
        show(
            m,
            Mat::Steel,
            [u - 0.25, v - 0.25, u + 0.25, v + 0.25],
            [GROUND - 0.1, GROUND + 0.05],
        );
        firm(
            m,
            Mat::Steel,
            [u - 0.27, v - 0.38, u + 0.27, v + 0.38],
            [GROUND + 0.75, GROUND + 1.0],
        );
        firm(
            m,
            Mat::Metal,
            [u - 0.24, v - 0.36, u + 0.24, v + 0.36],
            [GROUND + 1.0, GROUND + 1.22],
        );
        firm(
            m,
            Mat::Steel,
            [u - 0.2, v - 0.75, u + 0.2, v + 0.75],
            [GROUND + 0.86, GROUND + 0.9],
        );
        show(
            m,
            Mat::Steel,
            [u - 0.33, v - 0.25, u - 0.29, v + 0.25],
            [GROUND + 1.08, GROUND + 1.11],
        );
    }
    m.light(SITE.at(33.0, -5.5), GROUND + 3.2, 30_000.0, 9.0);
}

pub fn draw(s: &mut Scene) {
    let line = FENCE.map(|[u, v]| SITE.at(u, v));
    outdoors::fence(s, &line, 1.5, (0.12, 0.018), Mat::Metal);
    for (k, r) in HEDGES.into_iter().enumerate() {
        let along_u = k < 6;
        let (from, long) = if along_u {
            (r[0], r[2] - r[0])
        } else {
            (r[1], r[3] - r[1])
        };
        let count = ((long / 0.5) as usize).max(2);
        for i in 0..count {
            let t = from + 0.3 + (long - 0.6) * i as f32 / (count - 1) as f32;
            let at = if along_u {
                SITE.at(t, (r[1] + r[3]) / 2.0)
            } else {
                SITE.at((r[0] + r[2]) / 2.0, t)
            };
            shrub(s, at, 0.42 + 0.04 * (i % 3) as f32, Mat::DarkLeaf);
        }
    }
    for u in CONES {
        let at = SITE.at(u, -0.85);
        let y = map::ground(at);
        drum(s, M(Mat::DarkLeaf), at.into(), (y - 0.1, 0.42), (y + 0.3, 0.44), 9, 0.2);
        drum(s, M(Mat::DarkLeaf), at.into(), (y + 0.3, 0.44), (y + 1.3, 0.05), 9, 0.2);
    }
}
