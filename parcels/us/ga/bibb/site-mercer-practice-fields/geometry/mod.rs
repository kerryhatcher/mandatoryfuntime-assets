//! The smaller grounds of Mercer's athletics: three courts of sand by the student housing, the lawn between the ball fields and the
//! stadium where the teams practice, and the wall that holds the bank beside the tennis courts.
//!
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `notes/mercer-tennis-golf-arena.md` in the research cache.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::beam,
    st_joseph_church::shapes::{Ink::C, block, drum},
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Sand courts and practice field, Mercer University",
    evidence: &[
        Evidence {
            what: "The beds of sand with their courts, fence, pad and lamps, the lawn and the sled, the wall by the tennis courts",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Masts by the lawn, and the ground on both sides of the wall",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Piers of brick along the fence by the sand",
            known: Known::Seen,
            from: "Google's 3D view, looked at on 28 December 2026",
        },
        Evidence {
            what: "Height of the nets, the fence, its piers and the lamps",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The beds of sand, and the courts in them: the middle, the way along each, and half its length and width.
const BEDS: [[[f32; 2]; 4]; 2] = [
    [
        [-1288.5, 2327.5],
        [-1257.8, 2347.8],
        [-1273.0, 2370.5],
        [-1303.2, 2350.0],
    ],
    [
        [-1268.2, 2380.0],
        [-1246.1, 2364.3],
        [-1236.6, 2380.7],
        [-1257.7, 2395.2],
    ],
];
const COURTS: [(Vec2, Vec2); 3] = [
    (Vec2::new(-1288.3, 2344.1), Vec2::new(-0.553, 0.833)),
    (Vec2::new(-1273.0, 2354.2), Vec2::new(-0.553, 0.833)),
    (Vec2::new(-1251.8, 2379.7), Vec2::new(0.824, -0.566)),
];
const COURT: [f32; 2] = [8.0, 4.0];
/// The fence between the sand and the street, with its piers.
const FENCE: [[f32; 2]; 7] = [
    [-1286.6, 2327.0],
    [-1282.5, 2329.2],
    [-1275.7, 2333.0],
    [-1269.5, 2337.2],
    [-1263.2, 2342.0],
    [-1257.4, 2347.2],
    [-1258.4, 2350.4],
];
const LAMPS: [[f32; 2]; 2] = [[-1243.2, 2360.9], [-1275.5, 2375.2]];
const SHRUBS: [[f32; 3]; 2] = [[-1295.2, 2332.2, 1.1], [-1301.7, 2341.7, 1.1]];
/// Racks for bicycles in the strip of mulch along the car park.
const RACKS: [[f32; 2]; 3] = [[-1293.0, 2363.4], [-1287.6, 2367.3], [-1282.4, 2370.8]];
/// The masts round the lawn: place, and height of the head.
const MASTS: [([f32; 2], f32); 5] = [
    ([-1165.0, 2153.2], 51.4),
    ([-1166.2, 2194.4], 51.1),
    ([-1064.8, 2109.3], 50.6),
    ([-1066.0, 2149.8], 50.8),
    ([-1065.2, 2190.4], 51.5),
];
const LAWN: [[f32; 2]; 6] = [
    [-1165.0, 2131.0],
    [-1130.0, 2129.5],
    [-1108.0, 2116.0],
    [-1095.0, 2098.0],
    [-1065.6, 2098.0],
    [-1065.6, 2180.0],
];
/// The sled that the football players push.
const SLED: Vec2 = Vec2::new(-1148.0, 2181.5);
/// The wall of concrete: the bank is up to four metres higher on its western side.
const WALL: [Vec2; 2] = [Vec2::new(-1058.0, 2220.8), Vec2::new(-1057.2, 2248.2)];

fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}

/// How far behind the wall a place is, to the west, where the wall is beside it.
fn behind(p: Vec2) -> Option<f32> {
    let long = (WALL[1] - WALL[0]).normalize();
    let along = (p - WALL[0]).dot(long);
    (along > -0.5 && along < WALL[0].distance(WALL[1]) + 0.5).then(|| (p - WALL[0]).dot(long.perp()))
}
/// The ground is cut at the wall, and not a slope through it.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if (p.x - WALL[0].x).abs() > 4.0 || (p.y - 2234.5).abs() > 16.0 {
        return natural;
    }
    match behind(p) {
        Some(d) if d < 0.2 && d > -2.0 => natural.min(30.4),
        _ => natural,
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (c, along) in COURTS {
        // The net hangs between two posts, with room under it.
        let (a, b) = (c - along.perp() * 5.6, c + along.perp() * 5.6);
        let y = map::ground(c);
        for p in [a, b] {
            m.solid(
                Mat::Charcoal,
                outdoors::round(p, 0.07, 8),
                map::ground(p) - 0.4,
                y + 2.5,
            );
        }
        m.edge(a, b, 0.08, y - 0.3, y + 2.43);
        m.show(Mat::Trim, Model::band(a, b, 0.03), y + 2.36, y + 2.43);
        m.show(Mat::Trim, Model::band(a, b, 0.03), y + 1.43, y + 1.48);
    }
    for w in FENCE.windows(2) {
        for (a, b) in outdoors::pieces(&w.iter().map(|&p| p.into()).collect::<Vec<_>>(), 3.0) {
            m.edge(
                a,
                b,
                0.08,
                map::ground(a).min(map::ground(b)) - 0.4,
                map::ground(a).max(map::ground(b)) + 1.3,
            );
        }
    }
    for [x, z] in FENCE {
        let y = map::ground(Vec2::new(x, z));
        m.solid(
            Mat::RedBrick,
            outdoors::rect([x - 0.3, z - 0.3, x + 0.3, z + 0.3]),
            y - 0.5,
            y + 1.5,
        );
        m.show(
            Mat::Stone,
            outdoors::rect([x - 0.36, z - 0.36, x + 0.36, z + 0.36]),
            y + 1.5,
            y + 1.6,
        );
    }
    let pad = Vec2::new(-1257.7, 2342.6);
    m.show(
        Mat::Concrete,
        outdoors::rect([pad.x - 1.1, pad.y - 1.1, pad.x + 1.1, pad.y + 1.1]),
        map::ground(pad) - 0.5,
        map::ground(pad) + 0.12,
    );
    for [x, z] in LAMPS {
        let p = Vec2::new(x, z);
        m.solid(
            Mat::Charcoal,
            outdoors::round(p, 0.09, 8),
            map::ground(p) - 0.4,
            map::ground(p) + 3.9,
        );
    }
    for [x, z] in RACKS {
        let p = Vec2::new(x, z);
        let along = Vec2::new(0.82, 0.57);
        let y = map::ground(p);
        m.edge(p - along * 1.1, p + along * 1.1, 0.12, y - 0.3, y + 0.85);
    }
    for ([x, z], _) in MASTS {
        let p = Vec2::new(x, z);
        m.solid(
            Mat::Steel,
            outdoors::round(p, 0.2, 12),
            map::ground(p) - 0.6,
            map::ground(p) + 3.0,
        );
    }
    // The sled: a frame with seven pads.
    let y = map::ground(SLED);
    m.edge(SLED - Vec2::X * 2.7, SLED + Vec2::X * 2.7, 2.2, y - 0.3, y + 1.3);
    let count = 9;
    for i in 0..count {
        let (a, b) = (
            WALL[0].lerp(WALL[1], i as f32 / count as f32),
            WALL[0].lerp(WALL[1], (i + 1) as f32 / count as f32),
        );
        let west = (WALL[1] - WALL[0]).normalize().perp() * 1.6;
        let high = [a, b, a + west, b + west]
            .into_iter()
            .map(map::ground)
            .fold(30.0, f32::max)
            + 0.4;
        m.solid(Mat::Putty, Model::band(a, b, 0.35), 29.0, high);
    }
    m
});

static DETAIL: Detail = Detail {
    at: COURTS[0].0,
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground: paint,
};

fn paint(s: &mut Scene, tile: IVec2) {
    for bed in BEDS {
        s.lay(tile, Mat::Cream, &wound(bed.to_vec()), 3);
    }
    for (c, along) in COURTS {
        let [l, w] = COURT;
        let q = |a: f32, b: f32| c + along * a + along.perp() * b;
        for (a, b) in [
            (q(-l, -w), q(l, -w)),
            (q(-l, w), q(l, w)),
            (q(-l, -w), q(-l, w)),
            (q(l, -w), q(l, w)),
        ] {
            s.lay_path(
                tile,
                Mat::Navy,
                &[a, b],
                0.06,
                if (a - b).dot(along).abs() > 1.0 { 4 } else { 5 },
            );
        }
    }
    let line = |points: &[[f32; 2]]| points.iter().map(|&p| Vec2::from(p)).collect::<Vec<_>>();
    // The wide walk between the beds, the one along the car park, and the mulch beside it.
    s.lay_path(
        tile,
        Mat::Concrete,
        &line(&[[-1276.5, 2378.6], [-1247.4, 2358.6]]),
        4.6,
        2,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &line(&[[-1306.6, 2351.4], [-1296.0, 2359.6], [-1274.5, 2374.4]]),
        2.2,
        3,
    );
    s.lay_path(tile, Mat::Mulch, &line(&[[-1310.0, 2351.8], [-1281.0, 2371.8]]), 1.9, 2);
    s.lay(tile, Mat::Lawn, &wound(LAWN.to_vec()), 1);
}

fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    let black = C(0x25292c);
    for (c, along) in COURTS {
        let y = map::ground(c);
        let half = along.perp() * 5.5;
        for i in 0..=44 {
            let p = (c - half).lerp(c + half, i as f32 / 44.0);
            beam(s, black, lift(p, y + 1.45), lift(p, y + 2.4), 0.012, 0.012);
        }
        for h in [1.65, 1.85, 2.05, 2.22] {
            beam(s, black, lift(c - half, y + h), lift(c + half, y + h), 0.012, 0.012);
        }
    }
    for w in FENCE.windows(2) {
        for (a, b) in outdoors::pieces(&w.iter().map(|&p| p.into()).collect::<Vec<_>>(), 3.0) {
            for high in [0.15, 1.25] {
                beam(
                    s,
                    black,
                    lift(a, map::ground(a) + high),
                    lift(b, map::ground(b) + high),
                    0.05,
                    0.05,
                );
            }
            let count = (a.distance(b) / 0.16).ceil() as usize;
            for i in 0..=count {
                let p = a.lerp(b, i as f32 / count as f32);
                beam(
                    s,
                    black,
                    lift(p, map::ground(p) + 0.08),
                    lift(p, map::ground(p) + 1.3),
                    0.02,
                    0.02,
                );
            }
        }
    }
    for [x, z] in LAMPS {
        let y = map::ground(Vec2::new(x, z));
        drum(s, black, [x, z], (y + 3.9, 0.12), (y + 4.0, 0.2), 8, 0.0);
        drum(s, C(0xf6f0d8), [x, z], (y + 4.0, 0.16), (y + 4.45, 0.22), 8, 0.0);
        drum(s, black, [x, z], (y + 4.45, 0.26), (y + 4.75, 0.03), 8, 0.0);
    }
    for [x, z] in RACKS {
        let p = Vec2::new(x, z);
        let along = Vec2::new(0.82, 0.57);
        let y = map::ground(p);
        let points: Vec<Vec3> = (0..=24)
            .map(|i| {
                lift(
                    p + along * (i as f32 / 24.0 * 2.2 - 1.1),
                    y + 0.45 + 0.37 * (i as f32 * std::f32::consts::FRAC_PI_4).cos(),
                )
            })
            .collect();
        for w in points.windows(2) {
            beam(s, black, w[0], w[1], 0.05, 0.05);
        }
    }
    for [x, z, size] in SHRUBS {
        outdoors::shrub(s, Vec2::new(x, z), size, Mat::DarkLeaf);
    }
    for ([x, z], tall) in MASTS {
        let p = Vec2::new(x, z);
        let inward = Vec2::new(-(x + 1115.0).signum(), 0.0);
        let aside = inward.perp();
        drum(s, steel, [x, z], (map::ground(p) + 3.0, 0.2), (tall, 0.1), 10, 0.0);
        for (row, half) in [1.0_f32, 1.0].into_iter().enumerate() {
            let high = tall - 1.0 + row as f32 * 0.9;
            beam(
                s,
                steel,
                lift(p - aside * half, high),
                lift(p + aside * half, high),
                0.1,
                0.1,
            );
            for i in [-0.8, 0.0, 0.8] {
                let q = p + aside * i;
                beam(
                    s,
                    C(0xc9cfd2),
                    lift(q + inward * 0.1, high + 0.3),
                    lift(q + inward * 0.5, high + 0.12),
                    0.5,
                    0.5,
                );
                beam(
                    s,
                    C(0xf6f3e6),
                    lift(q + inward * 0.5, high + 0.12),
                    lift(q + inward * 0.52, high + 0.11),
                    0.44,
                    0.44,
                );
            }
        }
    }
    let y = map::ground(SLED);
    for z in [-0.9, 0.5] {
        block(
            s,
            steel,
            lift(SLED + Vec2::Y * z, y + 0.12),
            Vec3::X,
            Vec3::new(5.3, 0.1, 0.12),
        );
    }
    for i in 0..7 {
        let p = SLED + Vec2::new(-2.4 + i as f32 * 0.8, 0.0);
        beam(
            s,
            steel,
            lift(p - Vec2::Y * 0.9, y + 0.15),
            lift(p + Vec2::Y * 0.4, y + 0.85),
            0.08,
            0.08,
        );
        block(
            s,
            black,
            lift(p + Vec2::Y * 0.6, y + 0.75),
            way(Vec2::X),
            Vec3::new(0.42, 0.95, 0.24),
        );
    }
}
