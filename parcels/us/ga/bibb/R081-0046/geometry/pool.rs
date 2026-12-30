//! The swimming pool behind the building, its terrace, and what stands there.

use super::*;
use glam::IVec2;

use crate::city::world::{furniture::turned, outdoors::shrub};

/// The pool, with the corner that is cut off, and its bottom, its water, and the terrace.
pub const BASIN: [[f32; 2]; 5] = [[6.6, 26.3], [24.0, 26.3], [26.2, 28.2], [24.2, 33.3], [6.6, 33.3]];
pub const BOTTOM: f32 = -6.0;
pub const WATER: f32 = -4.95;
const DECK: f32 = -4.8;
/// The paved terrace, and the lower path along the far side.
const TERRACE: [f32; 4] = [-4.4, DEEP + 0.1, 27.0, 34.4];
const PATH: [f32; 4] = [-4.4, 34.4, 27.0, 35.3];
/// Wide steps down into the water at the south-west corner: from and to along the pool, and across it.
const STEPS: [f32; 4] = [19.4, 26.42, 23.4, 28.0];

pub fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::GreyBrick, &SITE.plan(TERRACE), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan(PATH), 2);
    for r in [
        [-4.4, 23.0, 27.0, 23.4],
        [2.0, DEEP + 0.1, 2.4, 26.0],
        [14.0, DEEP + 0.1, 14.4, 26.0],
    ] {
        s.lay(tile, Mat::Paver, &SITE.plan(r), 3);
    }
}

pub fn build(m: &mut Model) {
    m.floor(SITE.outline(&BASIN), BOTTOM, 0.2, Mat::PaleBlue, Mat::Concrete);
    let [a, p, b, q] = STEPS;
    m.ramp(
        SITE.at(a, (p + q) / 2.0),
        SITE.at(b, (p + q) / 2.0),
        q - p,
        BOTTOM,
        DECK,
        0.05,
        Mat::PaleBlue,
        Mat::PaleBlue,
    );
    for i in 0..5 {
        let from = a + (b - a) * i as f32 / 5.0;
        show(
            m,
            Mat::PaleBlue,
            [from, p, b, q],
            [BOTTOM + 0.24 * i as f32, BOTTOM + 0.24 * (i + 1) as f32],
        );
    }
    show(m, Mat::PaleBlue, [b, p, 23.95, q], [BOTTOM, DECK - 0.03]);
    m.floor(
        SITE.plan([b + 0.01, p - 0.4, 24.3, q]),
        DECK,
        0.05,
        Mat::Paver,
        Mat::Paver,
    );
    furniture(m);
}

const LOUNGERS: [([f32; 2], f32); 13] = [
    ([1.0, 28.6], 0.0),
    ([1.0, 29.8], 0.0),
    ([1.0, 31.0], 0.0),
    ([1.0, 32.2], 0.0),
    ([4.9, 28.0], 180.0),
    ([4.9, 29.2], 180.0),
    ([4.9, 30.4], 180.0),
    ([6.6, 22.0], 90.0),
    ([8.1, 22.0], 90.0),
    ([16.6, 22.0], 90.0),
    ([18.1, 22.0], 90.0),
    ([5.0, 31.6], 180.0),
    ([5.0, 32.8], 180.0),
];
const TABLES: [[f32; 2]; 3] = [[2.8, 21.2], [21.0, 22.4], [-2.4, 31.0]];

fn furniture(m: &mut Model) {
    for ([u, v], angle) in LOUNGERS {
        let at = SITE.at(u, v);
        let way = Vec2::from_angle(f32::to_radians(angle));
        let way = SITE.0.u * way.x + SITE.0.v * way.y;
        m.solid(
            Mat::PaintGrey,
            turned(at, way, [-0.5, -0.3, 1.0, 0.3]),
            DECK + 0.3,
            DECK + 0.36,
        );
        for (a, b) in [(-0.45, -0.28), (0.9, -0.28), (0.9, 0.24), (-0.45, 0.24)] {
            m.show(
                Mat::Charcoal,
                turned(at, way, [a, b, a + 0.04, b + 0.04]),
                DECK - 0.1,
                DECK + 0.3,
            );
        }
        // The back is raised.
        for i in 0..4 {
            let a = -0.5 - 0.11 * i as f32;
            m.solid(
                Mat::PaintGrey,
                turned(at, way, [a - 0.12, -0.3, a, 0.3]),
                DECK + 0.32 + 0.12 * i as f32,
                DECK + 0.46 + 0.12 * i as f32,
            );
        }
        m.show(
            Mat::Navy,
            turned(at, way, [-0.94, -0.22, -0.8, 0.22]),
            DECK + 0.82,
            DECK + 0.96,
        );
    }
    for [u, v] in TABLES {
        m.solid(
            Mat::Charcoal,
            crate::city::world::outdoors::round(SITE.at(u, v), 0.5, 12),
            DECK + 0.68,
            DECK + 0.72,
        );
        firm(
            m,
            Mat::Charcoal,
            [u - 0.03, v - 0.03, u + 0.03, v + 0.03],
            [DECK - 0.1, DECK + 2.5],
        );
        show(
            m,
            Mat::Charcoal,
            [u - 0.25, v - 0.25, u + 0.25, v + 0.25],
            [DECK - 0.1, DECK + 0.06],
        );
        for (a, b) in [(-0.85, 0.0), (0.85, 0.0), (0.0, 0.85), (0.0, -0.85)] {
            let ahead = -(SITE.0.u * a + SITE.0.v * b).normalize();
            let at = SITE.at(u + a, v + b);
            m.solid(
                Mat::PaintGrey,
                turned(at, ahead, [-0.24, -0.25, 0.22, 0.25]),
                DECK + 0.4,
                DECK + 0.44,
            );
            m.solid(
                Mat::PaintGrey,
                turned(at, ahead, [-0.28, -0.25, -0.24, 0.25]),
                DECK + 0.44,
                DECK + 0.88,
            );
            for (p, q) in [(-0.26, -0.25), (0.18, -0.25), (0.18, 0.21), (-0.26, 0.21)] {
                m.show(
                    Mat::Charcoal,
                    turned(at, ahead, [p, q, p + 0.04, q + 0.04]),
                    DECK - 0.1,
                    DECK + 0.4,
                );
            }
        }
    }
    // The corner sofa outdoors, and hedges along the building.
    for r in [[-3.8, 21.0, -3.0, 25.0], [-3.0, 21.0, -0.6, 21.8]] {
        firm(m, Mat::PaintGrey, r, [DECK - 0.1, DECK + 0.4]);
    }
    for r in [[-4.0, 21.0, -3.8, 25.0], [-4.0, 20.8, -0.6, 21.0]] {
        firm(m, Mat::Charcoal, r, [DECK - 0.1, DECK + 0.72]);
    }
    for r in HEDGES {
        firm(m, Mat::DarkLeaf, r, [DECK - 0.2, DECK + 0.62]);
    }
    for [u, v] in [[1.0, 30.0], [10.0, 24.6], [20.0, 24.6]] {
        m.light(SITE.at(u, v), DECK + 3.0, 30_000.0, 9.0);
    }
}

const HEDGES: [[f32; 4]; 4] = [
    [0.3, DEEP - 0.25, 3.2, DEEP + 0.35],
    [3.7, DEEP + 0.55, 9.2, DEEP + 1.15],
    [12.6, DEEP + 0.55, 21.3, DEEP + 1.15],
    [6.6, 34.45, 24.0, 34.95],
];

pub fn draw(s: &mut Scene) {
    let basin: Vec<Vec2> = BASIN.iter().map(|&[u, v]| SITE.at(u, v)).collect();
    let middle = basin.iter().sum::<Vec2>() / basin.len() as f32;
    for i in 0..basin.len() {
        let (a, b) = (basin[i], basin[(i + 1) % basin.len()]);
        let along = (b - a).normalize();
        let mut out = along.perp();
        if out.dot(a - middle) < 0.0 {
            out = -out;
        }
        let at = (a + b) / 2.0;
        let long = a.distance(b);
        // The wall of the basin, and the pale stone round its edge.
        let place = |d: f32, y: f32| Vec3::new(at.x + out.x * d, y, at.y + out.y * d);
        let way = Vec3::new(along.x, 0.0, along.y);
        block(
            s,
            M(Mat::PaleBlue),
            place(0.06, (BOTTOM - 0.1 + DECK - 0.02) / 2.0),
            way,
            Vec3::new(long + 0.12, DECK - 0.02 - BOTTOM + 0.1, 0.12),
        );
        block(
            s,
            M(Mat::Paver),
            place(0.18, DECK - 0.13),
            way,
            Vec3::new(long + 0.36, 0.3, 0.44),
        );
    }
    let corners: Vec<Vec3> = basin.iter().map(|p| Vec3::new(p.x, WATER, p.y)).collect();
    sheet3(s, C(0x2f7f8f), &corners, corners[0] + Vec3::Y * 5.0);
    sheet3(s, C(0x5fa6b0), &corners, corners[0] - Vec3::Y * 5.0);
    // Steel rails by the steps.
    for v in [26.52, 27.9] {
        for (u, y) in [(22.2, [DECK - 0.7, DECK + 0.5]), (23.6, [DECK - 0.1, DECK + 0.8])] {
            SITE.cuboid(s, M(Mat::Metal), [u - 0.02, u + 0.02], y, [v - 0.02, v + 0.02]);
        }
        let (a, b) = (SITE.p3(22.2, DECK + 0.5, v), SITE.p3(23.6, DECK + 0.8, v));
        crate::city::world::poplar_parks::beam(s, Mat::Metal, a, b, 0.04);
    }
    for (i, [u, v]) in TABLES.into_iter().enumerate() {
        let at = SITE.at(u, v);
        let cloth = if i == 1 { Mat::Charcoal } else { Mat::Navy };
        drum(s, M(cloth), at.into(), (DECK + 2.25, 1.45), (DECK + 2.7, 0.04), 8, 0.2);
        drum(s, M(cloth), at.into(), (DECK + 2.25, 1.45), (DECK + 2.26, 0.0), 8, 0.2);
    }
    for r in HEDGES {
        let long = r[2] - r[0];
        let count = (long / 0.5) as usize;
        for i in 0..count {
            let u = r[0] + 0.3 + (long - 0.6) * i as f32 / (count.max(2) - 1) as f32;
            shrub(
                s,
                SITE.at(u, (r[1] + r[3]) / 2.0),
                0.42 + 0.04 * (i % 3) as f32,
                Mat::DarkLeaf,
            );
        }
    }
}
