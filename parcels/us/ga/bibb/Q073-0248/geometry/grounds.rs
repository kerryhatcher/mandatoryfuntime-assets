// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The library's parking lot, drives, walks, hedge, sign and fence.

use std::f32::consts::PI;

use super::FRAME;
use crate::{civic::Model, *};

const LOT: &[[f32; 2]] = &[
    [-921.6, 221.0],
    [-918.0, 216.5],
    [-916.7, 213.0],
    [-917.5, 208.5],
    [-906.5, 208.5],
    [-907.8, 213.0],
    [-907.6, 220.0],
    [-905.0, 222.0],
    [-892.0, 219.0],
    [-883.6, 221.5],
    [-883.0, 268.0],
    [-875.0, 270.0],
    [-875.0, 277.0],
    [-883.0, 279.0],
    [-882.0, 290.0],
    [-928.2, 290.0],
    [-928.2, 268.6],
    [-921.6, 268.6],
];
/// The drive past the book window, out to Washington Avenue.
const DRIVE: &[[f32; 2]] = &[
    [-918.5, 221.8],
    [-926.0, 223.9],
    [-944.5, 223.2],
    [-948.2, 220.5],
    [-949.4, 215.0],
    [-949.5, 206.0],
];
/// The kerbed islands with trees, and the one that the canopy's piers stand on.
const ISLANDS: [[f32; 4]; 5] = [
    [-907.6, 211.0, -902.7, 222.0],
    [-909.5, 263.5, -897.5, 268.0],
    [-915.6, 277.5, -912.6, 288.0],
    [-896.6, 277.5, -893.4, 288.0],
    [-888.0, 264.0, -880.5, 268.5],
];
const PIER_ISLAND: [f32; 4] = [-918.4, 228.6, -915.8, 239.0];
/// The staff lot off College Street, and its way in.
const STAFF: [[f32; 4]; 2] = [
    [-980.5, 251.2, -960.2, 266.0],
    [-987.5, 255.2, -980.5, 262.8],
];
/// The walk from the drive past the old front to the middle of the College Street side.
pub(super) const WALK: &[[f32; 2]] = &[
    [-950.5, 219.5],
    [-972.5, 219.5],
    [-975.6, 220.5],
    [-977.4, 222.4],
    [-978.0, 225.0],
    [-978.0, 232.6],
];
/// The walk by the entrance widens into the parking lot here, with a round bed at its end.
const BULGE: &[[f32; 2]] = &[
    [-921.4, 241.6],
    [-920.6, 243.2],
    [-919.8, 244.6],
    [-918.6, 245.7],
    [-917.5, 246.4],
    [-916.8, 247.5],
    [-916.9, 248.4],
    [-917.7, 248.9],
    [-921.4, 249.0],
];
const BULGE_BED: Vec2 = Vec2::new(-918.6, 247.6);
/// The rack for bicycles there: three hoops on two rails, the outer two with a panel.
const BIKES: [[f32; 2]; 3] = [[-922.0, 248.1], [-921.15, 248.1], [-920.3, 248.1]];
/// The orange stand with a pump and tools to mend a bicycle, in a gap of the hedge.
const REPAIR: [f32; 2] = [-923.0, 245.6];
/// The fence along Magnolia Street, either side of the way in.
const FENCE: [[f32; 2]; 2] = [[224.0, 265.0], [281.0, 290.0]];
const FENCE_U: f32 = -881.6;

fn points(line: &[[f32; 2]]) -> Vec<Vec2> {
    line.iter().map(|&[u, v]| FRAME.at(u, v)).collect()
}

pub fn paved(p: Vec2) -> bool {
    let drive = points(DRIVE);
    contains(&FRAME.outline(LOT), p)
        || STAFF.iter().any(|&r| contains(&FRAME.rect(r), p))
        || drive
            .windows(2)
            .any(|w| map::distance_to_line(p, w[0], w[1]) < 2.2)
}

pub(super) fn build(m: &mut Model) {
    for [u, v] in BIKES {
        let p = FRAME.at(u, v);
        m.felt.push((
            outdoors::bike_rack_plan(p, FRAME.v),
            map::ground(p),
            map::ground(p) + 0.95,
        ));
    }
    let p = FRAME.at(REPAIR[0], REPAIR[1]);
    m.felt.push((
        outdoors::post_plan(p, 0.13),
        map::ground(p),
        map::ground(p) + 1.4,
    ));
    // A low brick wall with an iron rail on it, between brick piers.
    for [from, to] in FENCE {
        let steps = ((to - from) / 3.0).round() as usize;
        let at = |i: usize| FRAME.at(FENCE_U, from + (to - from) * i as f32 / steps as f32);
        for i in 0..=steps {
            let ground = map::ground(at(i));
            m.solid(
                Mat::RedBrick,
                Model::band(at(i) - FRAME.v * 0.25, at(i) + FRAME.v * 0.25, 0.5),
                ground - 0.6,
                ground + 1.5,
            );
            m.show(
                Mat::Concrete,
                Model::band(at(i) - FRAME.v * 0.3, at(i) + FRAME.v * 0.3, 0.6),
                ground + 1.5,
                ground + 1.6,
            );
            if i < steps {
                let low = ground.min(map::ground(at(i + 1)));
                m.solid(
                    Mat::RedBrick,
                    Model::band(at(i), at(i + 1), 0.3),
                    low - 0.6,
                    low + 0.6,
                );
                m.solid(
                    Mat::Metal,
                    Model::band(at(i), at(i + 1), 0.05),
                    low + 1.3,
                    low + 1.36,
                );
                for k in 1..12 {
                    let p = at(i).lerp(at(i + 1), k as f32 / 12.0);
                    m.show(
                        Mat::Metal,
                        Model::band(p, p + FRAME.v * 0.03, 0.03),
                        low + 0.6,
                        low + 1.42,
                    );
                }
            }
        }
    }
    // A low brick wall at the corner of the staff lot.
    for [a, b] in [
        [[-980.6, 249.9], [-976.1, 249.9]],
        [[-980.6, 249.7], [-980.6, 254.0]],
    ] {
        let (a, b) = (FRAME.at(a[0], a[1]), FRAME.at(b[0], b[1]));
        let ground = map::ground(a).min(map::ground(b));
        m.solid(
            Mat::RedBrick,
            Model::band(a, b, 0.4),
            ground - 0.6,
            ground + 0.95,
        );
        m.show(
            Mat::Concrete,
            Model::band(a, b, 0.5),
            ground + 0.95,
            ground + 1.05,
        );
    }
    // The curved white sign at the corner of College Street: panels between two piers.
    let ground = sign_ground();
    for i in 0..8 {
        let (a, b) = (sign_at(i as f32 / 8.0), sign_at((i + 1) as f32 / 8.0));
        m.solid(
            Mat::Trim,
            Model::band(a, b, 0.5),
            ground - 0.6,
            ground + 0.4,
        );
        m.solid(
            Mat::Trim,
            Model::band(a, b, 0.36),
            ground + 0.4,
            ground + 1.65,
        );
        m.solid(
            Mat::Trim,
            Model::band(a, b, 0.52),
            ground + 1.65,
            ground + 1.78,
        );
    }
    for (t, next) in [(-0.06, 0.0), (1.06, 1.0)] {
        let (p, along) = (sign_at(t), (sign_at(next) - sign_at(t)).normalize());
        for (wide, low, high) in [(0.78, -0.6, 0.4), (0.66, 0.4, 1.9), (0.88, 1.9, 2.05)] {
            m.solid(
                Mat::Trim,
                Model::band(p - along * wide / 2.0, p + along * wide / 2.0, wide),
                ground + low,
                ground + high,
            );
        }
    }
}

/// The middle of the sign's curve, its radius, and the angles of its ends.
const SIGN: ([f32; 2], f32, [f32; 2]) = ([-976.8, 215.8], 4.4, [PI + 0.35, PI + 1.47]);

/// A place on the sign, from 0 at one end to 1 at the other.
fn sign_at(t: f32) -> Vec2 {
    let ([u, v], radius, [from, to]) = SIGN;
    let (sin, cos) = (from + (to - from) * t).sin_cos();
    FRAME.at(u + cos * radius, v + sin * radius)
}

/// The lowest ground under the sign.
fn sign_ground() -> f32 {
    [0.0, 0.5, 1.0]
        .map(|t| map::ground(sign_at(t)))
        .into_iter()
        .fold(f32::MAX, f32::min)
}

pub(super) fn draw(s: &mut Scene) {
    // The sign's letters, each turned with the curve.
    let ([u, v], radius, [from, to]) = SIGN;
    let (middle, ground) = (FRAME.at(u, v), sign_ground());
    for (text, y) in [("WASHINGTON MEMORIAL", 1.28), ("LIBRARY", 0.92)] {
        const PIXEL: f32 = 0.032;
        let count = text.len() as f32;
        for (i, letter) in text.char_indices() {
            let turn = (from + to) / 2.0 - (i as f32 - (count - 1.0) / 2.0) * 6.0 * PIXEL / radius;
            let way = FRAME.u * turn.cos() + FRAME.v * turn.sin();
            let out = Vec3::new(way.x, 0.0, way.y);
            let p = middle + way * (radius + 0.2);
            s.letters(
                Mat::Charcoal,
                &letter.to_string(),
                Vec3::new(p.x, ground + y, p.y),
                Vec3::Y.cross(out),
                out,
                PIXEL,
            );
        }
    }
    let up = |p: Vec2, y: f32| Vec3::new(p.x, map::ground(p) + y, p.y);
    let bush = |s: &mut Scene, mat: Mat, u: f32, v: f32, size: f32| {
        s.mat(mat).tuft(
            up(FRAME.at(u, v), size * 0.55),
            Vec3::new(size, size * 0.8, size),
        )
    };
    for i in 0..31 {
        let size = 0.5 + s.random() * 0.15;
        if (240.0 + i as f32 * 0.86 - REPAIR[1]).abs() < 0.6 {
            continue;
        }
        bush(
            s,
            if i % 3 == 0 {
                Mat::FreshLeaf
            } else {
                Mat::DarkLeaf
            },
            -923.4,
            240.0 + i as f32 * 0.86,
            size,
        );
    }
    for (u, v) in [
        (-925.0, 226.0),
        (-926.4, 226.1),
        (-927.7, 226.1),
        (-950.0, 223.4),
        (-953.0, 223.4),
        (-982.0, 247.0),
        (-981.5, 253.0),
    ] {
        bush(s, Mat::DarkLeaf, u, v, 0.8);
    }
    for (u, v) in [
        (-923.5, 219.6),
        (-925.5, 220.6),
        (-927.8, 220.9),
        (-930.0, 220.8),
    ] {
        bush(s, Mat::DarkLeaf, u, v, 1.2);
    }
    let (along, across) = (
        Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
        Vec3::new(FRAME.v.x, 0.0, FRAME.v.y),
    );
    for (i, [u, v]) in BIKES.into_iter().enumerate() {
        if i == 1 {
            outdoors::bike_hoop(s, FRAME.at(u, v), FRAME.v, [0.3, 0.2, 0.92]);
        } else {
            outdoors::bike_rack(s, FRAME.at(u, v), FRAME.v);
        }
    }
    for side in [-0.3, 0.3] {
        s.mat(Mat::Metal).block(
            up(FRAME.at(BIKES[1][0], BIKES[1][1] + side), 0.03),
            along,
            Vec3::new(1.84, 0.05, 0.06),
        );
    }
    for (u, v) in [
        (0.0, 0.0),
        (-0.6, 0.45),
        (-0.4, -0.5),
        (0.5, 0.35),
        (0.55, -0.3),
    ] {
        bush(s, Mat::Ivy, BULGE_BED.x + u, BULGE_BED.y + v, 0.4);
    }
    // The stand: a tall case with two arms on top to hang a bicycle from, the pump beside it, and the tools on their cables.
    let at = |u: f32, v: f32, y: f32| up(FRAME.at(REPAIR[0] + u, REPAIR[1] + v), y);
    s.tinted(0xDD5A1E, |batch| {
        batch.block(at(0.0, 0.0, 0.66), across, Vec3::new(0.17, 1.32, 0.1));
        batch.block(at(0.0, 0.17, 0.4), across, Vec3::new(0.07, 0.8, 0.07));
        batch.block(at(0.0, 0.08, 0.01), across, Vec3::new(0.42, 0.02, 0.24));
    });
    let metal = s.mat(Mat::Metal);
    for side in [-0.06, 0.06] {
        metal.block(at(0.08, side, 1.36), along, Vec3::new(0.36, 0.05, 0.05));
    }
    metal.block(at(0.0, 0.17, 0.83), across, Vec3::new(0.24, 0.035, 0.035));
    for (i, low) in [0.42, 0.5, 0.36, 0.47].into_iter().enumerate() {
        let side = -0.06 + i as f32 * 0.04;
        metal.block(
            at(0.075, side, (1.05 + low) / 2.0),
            across,
            Vec3::new(0.006, 1.05 - low, 0.006),
        );
        metal.block(
            at(0.075, side, low - 0.06),
            across,
            Vec3::new(0.022, 0.14, 0.022),
        );
    }
}

pub(super) fn paint(s: &mut Scene, tile: IVec2) {
    let rect = |s: &mut Scene, mat: Mat, plan: [f32; 4], layer: i32| {
        s.lay(tile, mat, &FRAME.rect(plan), layer)
    };
    s.lay(tile, Mat::Asphalt, &FRAME.outline(LOT), 1);
    s.lay_path(tile, Mat::Asphalt, &points(DRIVE), 3.4, 1);
    // The staff lot behind the west wing.
    for lot in STAFF {
        rect(s, Mat::Asphalt, lot, 1);
    }
    rect(s, Mat::Concrete, [-960.2, 251.2, -957.7, 267.0], 2);
    rect(s, Mat::Concrete, [-924.1, 238.8, -921.2, 268.0], 2);
    rect(s, Mat::Mulch, [-924.1, 239.4, -922.9, 267.0], 3);
    s.lay(tile, Mat::Concrete, &FRAME.outline(BULGE), 2);
    s.lay(
        tile,
        Mat::Mulch,
        &civic::round(FRAME.at(BULGE_BED.x, BULGE_BED.y), 0.95, 12),
        3,
    );
    rect(s, Mat::Concrete, [-924.1, 228.6, -921.4, 238.8], 2);
    rect(s, Mat::Concrete, PIER_ISLAND, 2);
    s.lay_path(tile, Mat::Concrete, &points(WALK), 1.3, 2);
    rect(s, Mat::Concrete, [-987.5, 231.85, -976.7, 233.4], 2);
    for island in ISLANDS {
        rect(s, Mat::Concrete, island, 2);
        rect(
            s,
            Mat::Mulch,
            [
                island[0] + 0.2,
                island[1] + 0.2,
                island[2] - 0.2,
                island[3] - 0.2,
            ],
            3,
        );
    }
    let line = |s: &mut Scene, a: [f32; 2], b: [f32; 2], wide: f32| {
        s.lay(
            tile,
            Mat::WhitePaint,
            &Model::band(FRAME.at(a[0], a[1]), FRAME.at(b[0], b[1]), wide),
            3,
        )
    };
    for u in [-977.0, -974.5, -971.6, -968.5, -965.5, -962.0] {
        line(s, [u, 252.6], [u, 257.2], 0.1);
    }
    line(s, [-987.2, 258.8], [-980.6, 258.8], 0.1);
    // Stalls by the building, two rows in the middle, and one along the fence.
    for i in 0..7 {
        let v = 249.5 + i as f32 * 2.9;
        line(s, [-921.0, v], [-915.8, v], 0.1);
    }
    for v in [249.5, 253.8, 258.1] {
        for k in 0..6 {
            let u = -920.6 + k as f32 * 0.85;
            line(s, [u, v], [u + 0.5, v + 0.8], 0.1);
        }
    }
    for i in 0..10 {
        let v = 234.4 + i as f32 * 3.05;
        line(s, [-908.6, v], [-897.6, v], 0.1);
    }
    line(s, [-902.9, 231.5], [-902.9, 263.0], 0.1);
    for i in 0..14 {
        let v = 225.5 + i as f32 * 2.9;
        line(s, [-888.4, v], [-883.3, v], 0.1);
    }
    line(s, [-912.4, 209.0], [-912.4, 218.0], 0.1);
    // The arrow into the drive.
    line(s, [-921.5, 224.2], [-924.0, 224.2], 0.2);
    s.lay(
        tile,
        Mat::WhitePaint,
        &FRAME.outline(&[[-923.8, 223.6], [-923.8, 224.8], [-925.0, 224.2]]),
        3,
    );
}
