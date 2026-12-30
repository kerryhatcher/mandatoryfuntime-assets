//! Lays out the mall from tables: the roofs, the outside walls and doors, the floors round their wells, the stairs,
//! the shops and the large stores.

use glam::Vec2;

use super::FRAME;
use crate::{
    city::{Mat, world::kit::Model},
    map,
};

pub const LOWER: f32 = 0.0;
pub const UPPER: f32 = 5.6;
/// Below the lowest ground round the mall.
pub const FOOT: f32 = -3.5;
/// The ceilings of the two floors.
const LOW_CEILING: f32 = UPPER - 0.6;
const HIGH_CEILING: f32 = 10.5;
const STOREYS: [(f32, f32); 2] = [(LOWER, LOW_CEILING), (UPPER, HIGH_CEILING)];
/// How thick the outside walls are, and those inside.
const OUTER: f32 = 0.5;
const INNER: f32 = 0.2;

/// A rectangle under one roof.
pub struct Roof {
    pub plan: [f32; 4],
    pub top: f32,
    pub mat: Mat,
}

const fn roof(plan: [f32; 4], top: f32, mat: Mat) -> Roof {
    Roof { plan, top, mat }
}

/// The roofs, which tile the whole floor of the mall. The first four after the concourse are the large stores.
pub const ROOFS: [Roof; 9] = [
    // West store, once Sears.
    roof([-202.0, -59.0, -131.0, 47.0], 11.8, Mat::Cream),
    // North store, once Belk.
    roof([-55.0, -140.0, 14.0, -31.0], 12.0, Mat::Buff),
    // South store, once Davison's and then Macy's.
    roof([-18.0, 22.0, 57.0, 126.0], 12.8, Mat::Trim),
    // East store, once JCPenney.
    roof([100.0, -68.0, 165.0, 50.0], 11.5, Mat::TanBrick),
    // The concourse and its shops, from west to east.
    roof([-131.0, -69.0, -55.0, 58.0], 11.1, Mat::Stucco),
    roof([-55.0, -31.0, 14.0, 22.0], 11.2, Mat::Stucco),
    roof([-55.0, 22.0, -18.0, 58.0], 11.1, Mat::Stucco),
    roof([14.0, -69.0, 57.0, 22.0], 11.1, Mat::Stucco),
    roof([57.0, -69.0, 100.0, 70.0], 11.1, Mat::Stucco),
];

/// A public or store door in an outside wall: where it is, which floor it opens on, how wide it is, the way out,
/// and what is written over it.
struct Way {
    at: [f32; 2],
    floor: f32,
    width: f32,
    out: [f32; 2],
    sign: &'static str,
}

const fn way(at: [f32; 2], floor: f32, width: f32, out: [f32; 2], sign: &'static str) -> Way {
    Way {
        at,
        floor,
        width,
        out,
        sign,
    }
}

const NORTH: [f32; 2] = [0.0, -1.0];
const SOUTH: [f32; 2] = [0.0, 1.0];
const WEST: [f32; 2] = [-1.0, 0.0];
const EAST: [f32; 2] = [1.0, 0.0];

const WAYS: [Way; 11] = [
    way([-113.0, -69.0], LOWER, 8.0, NORTH, "MACON MALL"),
    way([-113.0, 58.0], UPPER, 8.0, SOUTH, "MACON MALL"),
    way([85.0, -69.0], UPPER, 8.0, NORTH, "MACON MALL"),
    way([85.0, 70.0], LOWER, 8.0, SOUTH, "CAFE CAROUSEL"),
    way([-165.0, 47.0], UPPER, 7.0, SOUTH, "BURLINGTON"),
    way([-202.0, 0.0], UPPER, 7.0, WEST, "BURLINGTON"),
    way([-20.0, -140.0], LOWER, 7.0, NORTH, "RHYTHM & RALLY"),
    way([-18.0, 88.0], UPPER, 7.0, WEST, ""),
    way([57.0, 100.0], LOWER, 7.0, EAST, ""),
    way([165.0, 0.0], LOWER, 7.0, EAST, ""),
    way([130.0, -68.0], UPPER, 7.0, NORTH, ""),
];

/// The walk up or down to a door, from the floor inside to the ground outside.
pub struct Apron {
    pub plan: Vec<[f32; 2]>,
    pub from: f32,
    pub to: f32,
    /// Its end at the door, and the one out on the ground.
    pub foot: Vec2,
    pub head: Vec2,
    wide: f32,
}

/// How far out from its door a walk meets the ground.
const APRON: f32 = 10.0;

pub fn aprons() -> impl Iterator<Item = Apron> {
    WAYS.iter().map(|way| {
        let (at, out) = (Vec2::from(way.at), Vec2::from(way.out));
        let foot = FRAME.at(at.x, at.y);
        let end = at + out * APRON;
        let head = FRAME.at(end.x, end.y);
        Apron {
            plan: Model::band(foot, head, way.width),
            from: way.floor,
            to: map::ground(head),
            foot,
            head,
            wide: way.width,
        }
    })
}

/// The corners of the outside wall, round from the north-west, and the height and colour of the wall that starts at
/// each.
const OUTLINE: [([f32; 2], f32, Mat); 26] = [
    ([-202.0, -59.0], 11.8, Mat::Cream),
    ([-131.0, -59.0], 11.8, Mat::Cream),
    ([-131.0, -69.0], 11.1, Mat::Stucco),
    ([-55.0, -69.0], 12.0, Mat::Buff),
    ([-55.0, -140.0], 12.0, Mat::Buff),
    ([14.0, -140.0], 12.0, Mat::Buff),
    ([14.0, -69.0], 11.1, Mat::Stucco),
    ([100.0, -69.0], 11.5, Mat::TanBrick),
    ([100.0, -68.0], 11.5, Mat::TanBrick),
    ([165.0, -68.0], 11.5, Mat::TanBrick),
    ([165.0, 50.0], 11.5, Mat::TanBrick),
    ([100.0, 50.0], 11.1, Mat::Stucco),
    ([100.0, 66.0], 11.1, Mat::Stucco),
    ([92.0, 70.0], 11.1, Mat::Stucco),
    ([78.0, 70.0], 11.1, Mat::Stucco),
    ([70.0, 66.0], 11.1, Mat::Stucco),
    ([57.0, 66.0], 12.8, Mat::Trim),
    ([57.0, 126.0], 12.8, Mat::Trim),
    ([-18.0, 126.0], 12.8, Mat::Trim),
    ([-18.0, 58.0], 11.1, Mat::Stucco),
    ([-55.0, 58.0], 11.1, Mat::Stucco),
    ([-75.0, 58.0], 11.1, Mat::Stucco),
    ([-131.0, 58.0], 11.1, Mat::Stucco),
    ([-131.0, 47.0], 11.8, Mat::Cream),
    ([-202.0, 47.0], 11.8, Mat::Cream),
    ([-202.0, -10.0], 11.8, Mat::Cream),
];

fn at([u, v]: [f32; 2]) -> Vec2 {
    FRAME.at(u, v)
}

fn outside(m: &mut Model) {
    for (i, &(a, top, mat)) in OUTLINE.iter().enumerate() {
        let (a, b) = (Vec2::from(a), Vec2::from(OUTLINE[(i + 1) % OUTLINE.len()].0));
        let along = (b - a).normalize();
        // The doors that are in this stretch of wall.
        let gaps: Vec<[f32; 4]> = WAYS
            .iter()
            .filter_map(|way| {
                let off = Vec2::from(way.at) - a;
                let (s, aside) = (off.dot(along), off.perp_dot(along).abs());
                (aside < 0.1 && s > 0.0 && s < a.distance(b)).then(|| {
                    [
                        s - way.width / 2.0,
                        s + way.width / 2.0,
                        way.floor - 0.1,
                        way.floor + 3.4,
                    ]
                })
            })
            .collect();
        m.wall(mat, at(a.into()), at(b.into()), OUTER, FOOT, top + 0.4, &gaps);
    }
    for way in &WAYS {
        let (door, out) = (Vec2::from(way.at), Vec2::from(way.out));
        let side = out.perp() * (way.width / 2.0 + 0.5);
        let canopy = [
            door + side,
            door - side,
            door - side + out * 3.0,
            door + side + out * 3.0,
        ];
        let red = way.sign == "MACON MALL";
        m.show(
            if red { Mat::RedCloth } else { Mat::Charcoal },
            FRAME.outline(&canopy.map(Into::into)),
            way.floor + 3.4,
            way.floor + 3.8,
        );
        if !way.sign.is_empty() {
            let out = FRAME.u * out.x + FRAME.v * out.y;
            m.sign(
                way.sign,
                Mat::LitSign,
                at(door.into()) + out * 3.1,
                way.floor + 4.4,
                out,
                0.11,
            );
        }
        m.light(at((door - out * 2.0).into()), way.floor + 3.2, 120_000.0, 12.0);
    }
    for apron in aprons() {
        m.ramp(
            apron.foot,
            apron.head,
            apron.wide,
            apron.from,
            apron.to,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
        // Where the ground stands above the walk, a low wall holds it back on each side.
        if apron.to > apron.from + 0.3 {
            let side = (apron.head - apron.foot).normalize().perp() * (apron.wide / 2.0 + 0.1);
            for side in [side, -side] {
                m.solid(
                    Mat::Concrete,
                    Model::band(apron.foot + side, apron.head + side, 0.2),
                    apron.from - 0.3,
                    apron.to + 0.2,
                );
            }
        }
    }
}

/// The white round drum at the corner of the south store, the two green domes, and the raised boxes on the roofs.
fn roofline(m: &mut Model) {
    let ring = |m: &mut Model, mat: Mat, [u, v]: [f32; 2], r: f32, low: f32, high: f32| {
        let corners: Vec<[f32; 2]> = (0..16)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 16.0;
                [u + r * a.cos(), v + r * a.sin()]
            })
            .collect();
        m.show(mat, FRAME.outline(&corners), low, high);
    };
    ring(m, Mat::Trim, [53.0, 127.0], 10.0, FOOT, 12.4);
    ring(m, Mat::Glass, [53.0, 127.0], 10.1, 7.0, 9.4);
    for dome in [[-112.0, -5.0], [84.0, -4.0]] {
        for (i, r) in [6.0, 5.0, 3.6, 2.0, 0.6].into_iter().enumerate() {
            let low = 11.1 + i as f32 * 1.1;
            ring(m, Mat::Sage, dome, r, low, low + 1.1);
        }
    }
    for (plan, low, top) in [
        ([-48.0, -44.0, 4.0, -33.0], 12.0, 18.2),
        ([110.0, -66.0, 155.0, -46.0], 11.5, 18.8),
    ] {
        m.show(Mat::TanBrick, FRAME.rect(plan), low, top);
    }
    // The higher roof along the concourse, its skylights, and the raised middle of the centre court.
    m.show(Mat::Roof, FRAME.rect([-93.0, -13.0, -40.0, 5.0]), 11.1, 13.4);
    m.show(Mat::Roof, FRAME.rect([40.0, -13.0, 72.0, 5.0]), 11.1, 13.4);
    m.show(Mat::Roof, FRAME.rect([-30.0, -24.0, 30.0, 20.0]), 11.2, 14.2);
    for u in (-87..-45).step_by(5).chain((42..68).step_by(5)) {
        m.show(
            Mat::Glass,
            FRAME.rect([u as f32, -7.0, u as f32 + 3.0, -1.0]),
            13.4,
            14.0,
        );
    }
    for u in (-24..24).step_by(7) {
        for v in [-9.0, -2.0, 5.0] {
            m.show(
                Mat::Glass,
                FRAME.rect([u as f32, v, u as f32 + 3.0, v + 3.0]),
                14.2,
                14.9,
            );
        }
    }
}

/// The wells in the upper floor, through which the lower one is seen.
const WELLS: [[f32; 4]; 8] = [
    // The west court, with its stair.
    [-122.0, -12.0, -102.0, 4.0],
    // Along the concourse, with a bridge across.
    [-90.0, -8.0, -72.0, 0.0],
    [-68.0, -8.0, -48.0, 0.0],
    // The centre court, with its escalators.
    [-28.0, -16.0, 24.0, 8.0],
    [44.0, -8.0, 68.0, 0.0],
    // The east court, with its stair and cascade.
    [76.0, -12.0, 94.0, 4.0],
    // The food court.
    [68.0, 22.0, 86.0, 46.0],
    // The one stair of the pickleball hall.
    [-24.0, -58.0, -20.0, -45.0],
];

/// What is left of a rectangle round a hole in it.
fn without([u0, v0, u1, v1]: [f32; 4], [a, b, c, d]: [f32; 4]) -> Vec<[f32; 4]> {
    if a >= u1 || c <= u0 || b >= v1 || d <= v0 {
        return vec![[u0, v0, u1, v1]];
    }
    let (left, right) = (a.max(u0), c.min(u1));
    let parts = [
        [u0, v0, left, v1],
        [right, v0, u1, v1],
        [left, v0, right, b.max(v0)],
        [left, d.min(v1), right, v1],
    ];
    parts
        .into_iter()
        .filter(|[u0, v0, u1, v1]| u1 - u0 > 0.01 && v1 - v0 > 0.01)
        .collect()
}

/// The floors, and the roofs over them.
fn floors(m: &mut Model) {
    for roof in &ROOFS {
        m.floor(FRAME.rect(roof.plan), LOWER, 0.3, Mat::Stone, Mat::Concrete);
        for piece in WELLS.iter().fold(vec![roof.plan], |pieces, &well| {
            pieces.into_iter().flat_map(|p| without(p, well)).collect()
        }) {
            m.floor(FRAME.rect(piece), UPPER, UPPER - LOW_CEILING, Mat::Stone, Mat::Trim);
        }
        m.show(Mat::Trim, FRAME.rect(roof.plan), HIGH_CEILING, HIGH_CEILING + 0.1);
        m.show(Mat::Roof, FRAME.rect(roof.plan), roof.top - 0.2, roof.top);
    }
    // Grey-green bands and dusty red panels in the tile of both floors.
    for floor in [LOWER, UPPER] {
        let mut inlay = |mat: Mat, plan: [f32; 4]| {
            let pieces = if floor == UPPER {
                WELLS.iter().fold(vec![plan], |pieces, &well| {
                    pieces.into_iter().flat_map(|p| without(p, well)).collect()
                })
            } else {
                vec![plan]
            };
            for piece in pieces {
                m.show(mat, FRAME.rect(piece), floor, floor + 0.012);
            }
        };
        for v in [-10.6, 2.0] {
            inlay(Mat::Sage, [-130.0, v, 99.0, v + 0.6]);
        }
        for u in (-90..70).step_by(14) {
            inlay(Mat::Maroon, [u as f32, -10.0, u as f32 + 3.0, 2.0]);
        }
    }
}

/// A rail along the edge of a floor.
fn rail(m: &mut Model, a: [f32; 2], b: [f32; 2], floor: f32) {
    let (p, q) = (at(a), at(b));
    // It is solid to the floor, and drawn as a top rail on thin posts.
    m.parts.push(crate::city::world::kit::Part {
        mat: Mat::Charcoal,
        plan: Model::band(p, q, 0.1),
        low: floor + 1.0,
        high: floor + 1.1,
        solid: true,
    });
    let posts = (p.distance(q) / 0.45).ceil().max(1.0) as i32;
    for i in 0..=posts {
        let c = p.lerp(q, i as f32 / posts as f32);
        m.show(
            Mat::Charcoal,
            Model::band(c - FRAME.u * 0.02, c + FRAME.u * 0.02, 0.04),
            floor,
            floor + 1.0,
        );
    }
}

/// A flight from one floor to the next, with a handrail up each side. It climbs from `a` to `b`.
fn flight(m: &mut Model, a: [f32; 2], b: [f32; 2], wide: f32, escalator: bool) {
    let (p, q) = (at(a), at(b));
    let (top, under) = if escalator {
        (Mat::Charcoal, Mat::Steel)
    } else {
        (Mat::PaintGrey, Mat::Trim)
    };
    m.ramp(p, q, wide, LOWER, UPPER, 0.3, top, under);
    let side = (q - p).normalize().perp() * (wide / 2.0);
    let count = p.distance(q).ceil() as i32;
    for i in 0..count {
        let [t0, t1] = [i, i + 1].map(|i| i as f32 / count as f32);
        let y = UPPER * t0;
        for side in [side, -side] {
            m.solid(
                if escalator { Mat::Steel } else { Mat::Charcoal },
                Model::band(p.lerp(q, t0) + side, p.lerp(q, t1) + side, 0.12),
                y + 0.7,
                y + 1.45,
            );
        }
        // The edge of each step.
        m.show(
            Mat::Sage,
            Model::band(p.lerp(q, t0) - side, p.lerp(q, t0) + side, 0.08),
            y + 0.02,
            y + 0.06,
        );
    }
}

/// Rails round every well, open where a flight arrives, and the flights themselves.
fn wells(m: &mut Model) {
    // Where each flight starts and ends. It ends at the edge of a well, which the rail leaves open there.
    let flights: [([f32; 2], [f32; 2], f32, bool); 8] = [
        ([-111.0, -4.0], [-122.0, -4.0], 4.0, false),
        ([-13.0, -13.0], [-28.0, -13.0], 2.0, true),
        ([-13.0, 5.0], [-28.0, 5.0], 2.0, true),
        ([83.0, -4.0], [94.0, -4.0], 4.0, false),
        ([77.0, 34.0], [77.0, 46.0], 3.0, false),
        ([82.0, 34.0], [82.0, 46.0], 2.0, true),
        ([-22.0, -47.0], [-22.0, -58.0], 3.6, false),
        // The escalator inside the south store.
        ([10.0, 70.0], [10.0, 84.0], 2.4, true),
    ];
    for &(a, b, wide, escalator) in &flights {
        flight(m, a, b, wide, escalator);
    }
    for &[u0, v0, u1, v1] in &WELLS {
        for (a, b) in [
            ([u0, v0], [u1, v0]),
            ([u1, v0], [u1, v1]),
            ([u1, v1], [u0, v1]),
            ([u0, v1], [u0, v0]),
        ] {
            let (a, b) = (Vec2::from(a), Vec2::from(b));
            let along = (b - a).normalize();
            // Gaps where a flight arrives.
            let mut gaps: Vec<[f32; 2]> = flights
                .iter()
                .filter_map(|&(_, head, wide, _)| {
                    let off = Vec2::from(head) - a;
                    let (s, aside) = (off.dot(along), off.perp_dot(along).abs());
                    (aside < 0.1 && s > 0.0 && s < a.distance(b)).then_some([s - wide / 2.0, s + wide / 2.0])
                })
                .collect();
            gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut from = 0.0;
            for [s0, s1] in gaps.into_iter().chain([[a.distance(b), a.distance(b)]]) {
                if s0 - from > 0.05 {
                    rail(m, (a + along * from).into(), (a + along * s0).into(), UPPER);
                }
                from = s1;
            }
        }
    }
}

/// A round white column from the lower floor to the ceiling.
fn column(m: &mut Model, [u, v]: [f32; 2]) {
    let corners: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            [u + 0.35 * a.cos(), v + 0.35 * a.sin()]
        })
        .collect();
    m.solid(Mat::Trim, FRAME.outline(&corners), LOWER, HIGH_CEILING);
}

/// A planter of red marble with leaves in it, and a small tree or not.
fn planter(m: &mut Model, [u, v]: [f32; 2], floor: f32, tree: bool) {
    m.solid(
        Mat::Maroon,
        FRAME.rect([u - 0.8, v - 0.8, u + 0.8, v + 0.8]),
        floor,
        floor + 0.55,
    );
    m.show(
        Mat::FreshLeaf,
        FRAME.rect([u - 0.65, v - 0.65, u + 0.65, v + 0.65]),
        floor + 0.55,
        floor + 0.85,
    );
    if tree {
        m.show(
            Mat::Bark,
            FRAME.rect([u - 0.07, v - 0.07, u + 0.07, v + 0.07]),
            floor + 0.55,
            floor + 3.0,
        );
        for (half, low, high) in [(0.9, 2.6, 3.0), (1.3, 3.0, 3.5), (0.8, 3.5, 4.0)] {
            m.show(
                Mat::DarkLeaf,
                FRAME.rect([u - half, v - half, u + half, v + half]),
                floor + low,
                floor + high,
            );
        }
    }
}

fn bench(m: &mut Model, [u, v]: [f32; 2], floor: f32) {
    m.solid(
        Mat::Bark,
        FRAME.rect([u - 1.0, v - 0.25, u + 1.0, v + 0.25]),
        floor + 0.38,
        floor + 0.46,
    );
    m.show(
        Mat::Bark,
        FRAME.rect([u - 1.0, v + 0.2, u + 1.0, v + 0.3]),
        floor + 0.46,
        floor + 0.95,
    );
    for u in [u - 0.9, u + 0.9] {
        m.show(
            Mat::Charcoal,
            FRAME.rect([u - 0.05, v - 0.25, u + 0.05, v + 0.25]),
            floor,
            floor + 0.38,
        );
    }
}

/// The fountains, planting, columns, benches and lamps of the concourse and its courts.
fn concourse(m: &mut Model) {
    // The centre court's long shallow pool, with square islands of planting and small jets.
    let pool = [-4.0, -8.0, 18.0, 0.0];
    for (a, b) in [
        ([pool[0], pool[1]], [pool[2], pool[1]]),
        ([pool[2], pool[1]], [pool[2], pool[3]]),
        ([pool[2], pool[3]], [pool[0], pool[3]]),
        ([pool[0], pool[3]], [pool[0], pool[1]]),
    ] {
        m.solid(Mat::Maroon, Model::band(at(a), at(b), 0.5), LOWER, 0.5);
    }
    m.show(Mat::Water, FRAME.rect(pool), LOWER, 0.3);
    for u in [0.0, 7.0, 14.0] {
        planter(m, [u, -4.0], LOWER, true);
    }
    for u in [3.5, 10.5] {
        for v in [-6.0, -2.0] {
            m.show(
                Mat::ClearGlass,
                FRAME.rect([u - 0.06, v - 0.06, u + 0.06, v + 0.06]),
                0.3,
                1.4,
            );
        }
    }
    // The east court's half-round cascade, stepping down beside the stair and clear of its foot.
    for (i, r) in [2.8, 2.1, 1.4, 0.7].into_iter().enumerate() {
        let low = 0.45 * i as f32;
        let half: Vec<[f32; 2]> = (0..=8)
            .map(|k| {
                let a = std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 8.0;
                [87.0 + r * a.cos(), -9.0 + r * a.sin()]
            })
            .collect();
        m.solid(Mat::Maroon, FRAME.outline(&half), low, low + 0.45);
        m.show(Mat::Water, FRAME.outline(&half), low + 0.45, low + 0.47);
    }
    // The planted bed that the west court's stair rises from.
    for v in [-9.0, 1.0] {
        planter(m, [-108.0, v], LOWER, true);
    }
    for u in [-92.0, -70.0, -46.0, -34.0, 30.0, 42.0, 70.0] {
        for v in [-10.0, 2.0] {
            column(m, [u, v]);
        }
    }
    for u in [-80.0, -58.0, 32.0, 56.0] {
        planter(m, [u, -4.0], LOWER, true);
        bench(m, [u + 4.0, -4.0], LOWER);
        bench(m, [u - 4.0, -4.0], LOWER);
    }
    for u in [-32.0, 28.0] {
        planter(m, [u, -20.0], LOWER, true);
        planter(m, [u, 14.0], LOWER, true);
        planter(m, [u, -20.0], UPPER, false);
        bench(m, [u, 14.0 - 2.0], UPPER);
    }
    // The white space frame over the centre court.
    for u in (-24..=24).step_by(6) {
        m.show(
            Mat::Trim,
            FRAME.rect([u as f32 - 0.08, -24.0, u as f32 + 0.08, 18.0]),
            9.9,
            10.05,
        );
    }
    for v in (-24..=18).step_by(6) {
        m.show(
            Mat::Trim,
            FRAME.rect([-24.0, v as f32 - 0.08, 24.0, v as f32 + 0.08]),
            9.75,
            9.9,
        );
    }
    // Panels of light in the ceilings, and the lamps that light the way.
    for u in (-124..=96).step_by(12) {
        let u = u as f32;
        m.show(
            Mat::SignGlow,
            FRAME.rect([u - 1.0, -4.6, u + 1.0, -3.4]),
            HIGH_CEILING - 0.05,
            HIGH_CEILING,
        );
        for v in [-10.0, 2.0] {
            m.show(
                Mat::SignGlow,
                FRAME.rect([u - 0.3, v - 0.3, u + 0.3, v + 0.3]),
                LOW_CEILING - 0.05,
                LOW_CEILING,
            );
        }
        m.light(at([u, -4.0]), 9.2, 350_000.0, 18.0);
        m.light(at([u, -10.0]), 4.0, 140_000.0, 14.0);
    }
    for [u, v] in [[-8.0, -24.0], [8.0, 16.0], [-8.0, 16.0], [8.0, -24.0]] {
        m.light(at([u, v]), 4.0, 160_000.0, 14.0);
        m.light(at([u, v]), 9.2, 200_000.0, 16.0);
    }
    // The directory that stands in the centre court, and the mall's name over it.
    for floor in [LOWER, UPPER] {
        m.solid(
            Mat::Charcoal,
            FRAME.rect([-36.0, -5.0, -35.7, -3.0]),
            floor,
            floor + 2.3,
        );
        m.sign(
            "YOU ARE HERE",
            Mat::SignGlow,
            at([-35.69, -4.0]),
            floor + 1.8,
            FRAME.u,
            0.022,
        );
        m.sign(
            "BELK   SEARS",
            Mat::WhitePaint,
            at([-35.69, -4.0]),
            floor + 1.4,
            FRAME.u,
            0.022,
        );
        m.sign(
            "MACYS   PENNEY",
            Mat::WhitePaint,
            at([-35.69, -4.0]),
            floor + 1.1,
            FRAME.u,
            0.022,
        );
    }
}

/// What a shop has in it.
#[derive(Clone, Copy, PartialEq)]
enum Fit {
    /// Racks of clothes and shelves.
    Clothes(Mat),
    Shoes,
    /// Glass counters.
    Counters,
    /// Shelves of books, discs or gifts.
    Shelves,
    Office,
    Food,
    /// Nothing, behind a shut grille.
    Shut,
}

/// A row of shops of equal width, side by side.
struct Row {
    /// Its front, from the first shop to the last, and how far back the shops go from it.
    from: [f32; 2],
    to: [f32; 2],
    deep: f32,
    floor: f32,
    shops: &'static [(&'static str, Fit)],
}

use Fit::{Clothes, Counters, Food, Office, Shelves, Shoes, Shut};

const ROWS: &[Row] = &[
    // The north side of the concourse, from the west. A row goes back to the left of the way from `from` to `to`.
    Row {
        from: [-55.0, -12.0],
        to: [-93.0, -12.0],
        deep: 20.0,
        floor: LOWER,
        shops: &[
            ("RADIO SHACK", Shelves),
            ("CAMERONS BOOKS", Shelves),
            ("UNDERGROUND STATION", Shoes),
            ("PICKY BOO", Clothes(Mat::Rose)),
        ],
    },
    Row {
        from: [-55.0, -12.0],
        to: [-93.0, -12.0],
        deep: 20.0,
        floor: UPPER,
        shops: &[
            ("HOT TOPIC", Clothes(Mat::DarkCloth)),
            ("JOURNEYS", Shoes),
            ("", Shut),
            ("ANGEL WEAR", Clothes(Mat::Rose)),
        ],
    },
    Row {
        from: [72.0, -12.0],
        to: [40.0, -12.0],
        deep: 20.0,
        floor: LOWER,
        shops: &[("THINGS REMEMBERED", Shelves), ("", Shut), ("FOOT LOCKER", Shoes)],
    },
    Row {
        from: [72.0, -12.0],
        to: [40.0, -12.0],
        deep: 20.0,
        floor: UPPER,
        shops: &[("SK LEATHER", Clothes(Mat::Bark)), ("", Shut), ("PAYLESS", Shoes)],
    },
    // The south side.
    Row {
        from: [-93.0, 4.0],
        to: [-40.0, 4.0],
        deep: 22.0,
        floor: LOWER,
        shops: &[
            ("MCDONALDS", Food),
            ("VERIZON", Counters),
            ("", Shut),
            ("ELITE FASHIONS", Clothes(Mat::Plum)),
            ("CLAIRES", Counters),
        ],
    },
    Row {
        from: [-93.0, 4.0],
        to: [-40.0, 4.0],
        deep: 22.0,
        floor: UPPER,
        shops: &[
            ("BASKIN ROBBINS", Food),
            ("MORIS GIFTS", Shelves),
            ("CHICK-FIL-A", Food),
            ("", Shut),
            ("WATCHES UNLIMITED", Counters),
        ],
    },
    Row {
        from: [40.0, 4.0],
        to: [57.0, 4.0],
        deep: 18.0,
        floor: LOWER,
        shops: &[("KIDS FOOT LOCKER", Shoes), ("AEROPOSTALE", Clothes(Mat::Navy))],
    },
    Row {
        from: [40.0, 4.0],
        to: [57.0, 4.0],
        deep: 18.0,
        floor: UPPER,
        shops: &[("ICING", Counters), ("HAT SHACK", Shelves)],
    },
    // The north-west passage, on the lower floor: today's county offices.
    Row {
        from: [-118.0, -23.0],
        to: [-118.0, -68.0],
        deep: -12.0,
        floor: LOWER,
        shops: &[
            ("PLANNING & ZONING", Office),
            ("SAFEBUILT", Office),
            ("LITERACY ALLIANCE", Office),
        ],
    },
    Row {
        from: [-108.0, -68.0],
        to: [-108.0, -23.0],
        deep: -13.0,
        floor: LOWER,
        shops: &[("", Shut), ("RADIO SHACK", Shut)],
    },
    // The south-west side: the library annex below, and the passage to the south door above.
    Row {
        from: [-93.0, 14.0],
        to: [-130.0, 14.0],
        deep: -30.0,
        floor: LOWER,
        shops: &[("LIBRARY ANNEX", Shelves)],
    },
    Row {
        from: [-118.0, 57.0],
        to: [-118.0, 14.0],
        deep: -12.0,
        floor: UPPER,
        shops: &[("", Shut), ("", Shut), ("RUE21", Clothes(Mat::Coral)), ("", Shut)],
    },
    Row {
        from: [-108.0, 14.0],
        to: [-108.0, 57.0],
        deep: -14.0,
        floor: UPPER,
        shops: &[("", Shut), ("JUSTICE", Clothes(Mat::Plum)), ("", Shut), ("", Shut)],
    },
    // The north-east passage, on the upper floor.
    Row {
        from: [90.0, -24.0],
        to: [90.0, -68.0],
        deep: 9.6,
        floor: UPPER,
        shops: &[
            ("CHILDRENS PLACE", Clothes(Mat::Teal)),
            ("MARKS & MORGAN", Counters),
            ("MENS WEARHOUSE", Clothes(Mat::Charcoal)),
            ("", Shut),
        ],
    },
    Row {
        from: [80.0, -68.0],
        to: [80.0, -24.0],
        deep: 8.0,
        floor: UPPER,
        shops: &[("MORRISONS", Food), ("", Shut)],
    },
];

/// A shop's walls, front, name and fittings. The front is from `a` to `b`, and `back` leads from it to the far wall.
fn shop(m: &mut Model, a: Vec2, b: Vec2, back: Vec2, floor: f32, name: &str, fit: Fit) {
    let ceiling = STOREYS.iter().find(|s| s.0 == floor).map_or(HIGH_CEILING, |s| s.1);
    let (wide, deep) = (a.distance(b), back.length());
    let (along, inward) = ((b - a) / wide, back / deep);
    // A place in the shop: along its front, and back from it.
    let p = |s: f32, d: f32| a + along * s + inward * d;
    let part = |s0: f32, s1: f32, d0: f32, d1: f32| {
        [p(s0, d0), p(s1, d0), p(s1, d1), p(s0, d1)]
            .map(<[f32; 2]>::from)
            .to_vec()
    };
    for (from, to) in [
        (p(0.0, 0.0), p(0.0, deep)),
        (p(wide, 0.0), p(wide, deep)),
        (p(0.0, deep), p(wide, deep)),
    ] {
        m.wall(Mat::Cream, from, to, INNER, floor, ceiling, &[]);
    }
    // The front: a band with the name over glass, with a way in at the middle.
    let door = (wide * 0.45).clamp(2.2, 4.5);
    let (s0, s1) = ((wide - door) / 2.0, (wide + door) / 2.0);
    m.solid(Mat::Trim, part(0.0, wide, -0.12, 0.12), floor + 3.3, ceiling);
    for (from, to) in [(0.0, s0), (s1, wide)] {
        m.solid(Mat::ClearGlass, part(from, to, -0.03, 0.03), floor, floor + 3.3);
        for s in [from, to] {
            m.show(Mat::Charcoal, part(s - 0.06, s + 0.06, -0.08, 0.08), floor, floor + 3.3);
        }
    }
    let size = (wide * 0.8 / (name.len().max(1) as f32 * 6.0)).min(0.07);
    if !name.is_empty() {
        m.sign(name, Mat::SignGlow, p(wide / 2.0, -0.14), floor + 3.9, -inward, size);
    }
    if fit == Shut {
        for i in 0..14 {
            let y = floor + 0.12 + i as f32 * 0.23;
            m.solid(Mat::Steel, part(s0, s1, -0.02, 0.02), y, y + 0.05);
        }
        for i in 0..=(door / 0.3) as i32 {
            let s = s0 + i as f32 * 0.3;
            m.show(Mat::Steel, part(s, s + 0.03, -0.02, 0.02), floor, floor + 3.3);
        }
        return;
    }
    m.light(p(wide / 2.0, deep * 0.45), ceiling - 0.6, 160_000.0, 13.0);
    m.show(
        Mat::SignGlow,
        part(wide / 2.0 - 0.6, wide / 2.0 + 0.6, deep * 0.45 - 0.6, deep * 0.45 + 0.6),
        ceiling - 0.04,
        ceiling,
    );
    // Fittings keep to the sides and the back, so that the middle can be walked.
    let mut put = |mat: Mat, [s0, s1, d0, d1]: [f32; 4], low: f32, high: f32| {
        m.solid(mat, part(s0, s1, d0, d1), floor + low, floor + high)
    };
    match fit {
        Clothes(cloth) => {
            let mut d = 3.0;
            while d < deep - 3.0 {
                for s in [wide * 0.22, wide * 0.78] {
                    put(Mat::Steel, [s - 0.8, s + 0.8, d, d + 0.08], 1.45, 1.5);
                    put(cloth, [s - 0.75, s + 0.75, d - 0.2, d + 0.3], 0.5, 1.42);
                }
                d += 3.2;
            }
            put(Mat::Pine, [wide * 0.3, wide * 0.7, deep - 1.6, deep - 1.0], 0.0, 1.05);
        }
        Shoes => {
            for s in [0.2, wide - 0.7] {
                for y in [0.4, 0.95, 1.5] {
                    put(Mat::Pine, [s, s + 0.5, 1.5, deep - 2.0], y, y + 0.06);
                    put(Mat::DarkCloth, [s + 0.12, s + 0.38, 1.7, deep - 2.2], y + 0.06, y + 0.2);
                }
            }
            put(
                Mat::Bark,
                [wide / 2.0 - 0.3, wide / 2.0 + 0.3, 4.0, deep - 5.0],
                0.0,
                0.45,
            );
        }
        Counters => {
            for s in [0.9, wide - 1.6] {
                put(Mat::Charcoal, [s, s + 0.7, 1.5, deep - 3.0], 0.0, 0.75);
                put(Mat::ClearGlass, [s, s + 0.7, 1.5, deep - 3.0], 0.75, 1.1);
            }
        }
        Shelves => {
            for (s0, s1) in [(0.2, 0.7), (wide - 0.7, wide - 0.2)] {
                put(Mat::Pine, [s0, s1, 1.0, deep - 1.0], 0.0, 2.1);
            }
            let mut d = 6.0;
            while d < deep - 3.0 {
                put(Mat::Pine, [wide * 0.25, wide * 0.75, d, d + 0.5], 0.0, 1.5);
                put(
                    Mat::BlueCloth,
                    [wide * 0.27, wide * 0.73, d - 0.03, d + 0.53],
                    1.0,
                    1.35,
                );
                d += 3.5;
            }
        }
        Office => {
            put(Mat::Pine, [wide * 0.15, wide * 0.6, 3.5, 4.2], 0.0, 1.1);
            let mut d = 8.0;
            while d < deep - 2.0 {
                for s in [wide * 0.2, wide * 0.7] {
                    put(Mat::Pine, [s - 0.8, s + 0.8, d, d + 0.8], 0.7, 0.76);
                    put(Mat::Charcoal, [s - 0.25, s + 0.25, d + 0.5, d + 0.56], 0.76, 1.15);
                    put(Mat::Navy, [s - 0.25, s + 0.25, d - 0.7, d - 0.2], 0.0, 0.5);
                }
                d += 3.0;
            }
        }
        Food => {
            put(Mat::RedCloth, [0.3, wide - 1.5, deep - 4.0, deep - 3.2], 0.0, 1.1);
            put(Mat::Steel, [0.3, wide - 0.3, deep - 1.0, deep - 0.3], 0.0, 0.95);
            let mut d = 2.5;
            while d < deep - 7.0 {
                for s in [wide * 0.2, wide * 0.8] {
                    put(Mat::Trim, [s - 0.4, s + 0.4, d, d + 0.8], 0.72, 0.76);
                    put(Mat::Charcoal, [s - 0.05, s + 0.05, d + 0.35, d + 0.45], 0.0, 0.72);
                }
                d += 2.6;
            }
        }
        Shut => {}
    }
}

fn shops(m: &mut Model) {
    for row in ROWS {
        let (from, to) = (at(row.from), at(row.to));
        let along = (to - from).normalize();
        // Back from the front: to the right of the way along it for a positive depth.
        let back = along.perp() * row.deep;
        let each = (to - from) / row.shops.len() as f32;
        for (i, &(name, fit)) in row.shops.iter().enumerate() {
            let a = from + each * i as f32;
            shop(m, a, a + each, back, row.floor, name, fit);
        }
    }
}

/// An inside wall along `u` or `v`, with openings given by their middle and width.
fn partition(m: &mut Model, mat: Mat, a: [f32; 2], b: [f32; 2], floor: f32, ceiling: f32, openings: &[[f32; 2]]) {
    let from = Vec2::from(a);
    let along = (Vec2::from(b) - from).normalize();
    let gaps: Vec<[f32; 4]> = openings
        .iter()
        .map(|&[middle, width]| {
            let s = (Vec2::splat(middle) - from).dot(along.abs()) * along.element_sum().signum();
            [s - width / 2.0, s + width / 2.0, floor - 0.1, floor + 3.2]
        })
        .collect();
    m.wall(mat, at(a), at(b), INNER * 1.5, floor, ceiling, &gaps);
}

/// The walls between the concourse, the shops and the four large stores, on both floors.
fn partitions(m: &mut Model) {
    for (floor, ceiling) in STOREYS {
        let lower = floor == LOWER;
        // The fronts of the large stores.
        partition(
            m,
            Mat::Trim,
            [-131.0, -59.0],
            [-131.0, 47.0],
            floor,
            ceiling,
            &[[-4.0, 16.0]],
        );
        partition(
            m,
            Mat::Trim,
            [-55.0, -31.0],
            [14.0, -31.0],
            floor,
            ceiling,
            &[[-9.0, 22.0]],
        );
        partition(
            m,
            Mat::Trim,
            [-18.0, 22.0],
            [57.0, 22.0],
            floor,
            ceiling,
            &[[2.0, 20.0]],
        );
        partition(
            m,
            Mat::Trim,
            [100.0, -68.0],
            [100.0, 50.0],
            floor,
            ceiling,
            &[[-4.0, 12.0]],
        );
        // The sides of the large stores, where shops and passages run past them.
        partition(m, Mat::Cream, [-55.0, -69.0], [-55.0, -31.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [14.0, -69.0], [14.0, -31.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [-18.0, 22.0], [-18.0, 58.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [57.0, 22.0], [57.0, 66.0], floor, ceiling, &[]);
        // What closes the concourse off from the space behind the shops.
        partition(m, Mat::Cream, [-93.0, -23.0], [-93.0, -12.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [-93.0, 4.0], [-93.0, 14.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [-55.0, -31.0], [-55.0, -12.0], floor, ceiling, &[]);
        partition(
            m,
            Mat::Cream,
            [-55.0, -12.0],
            [-40.0, -12.0],
            floor,
            ceiling,
            &[[-47.0, 2.0]],
        );
        partition(m, Mat::Cream, [-40.0, 4.0], [-40.0, 22.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [-40.0, 22.0], [-18.0, 22.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [40.0, -31.0], [40.0, -12.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [14.0, -31.0], [40.0, -31.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [72.0, -24.0], [72.0, -12.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [72.0, 4.0], [72.0, 15.0], floor, ceiling, &[]);
        partition(m, Mat::Cream, [57.0, 4.0], [72.0, 4.0], floor, ceiling, &[[64.0, 0.1]]);
        // The passages: each floor has its own.
        // The courts' walls at the mouths of the passages, which are open on one floor each. The passages' sides are
        // the fronts of their shops. Below the south-west one, the library's front is the wall.
        let mouths: [(f32, f32, [f32; 2], bool); 3] = [
            (-131.0, -93.0, [-113.0, -23.0], lower),
            (-131.0, -93.0, [-113.0, 14.0], !lower),
            (72.0, 100.0, [85.0, -24.0], !lower),
        ];
        for (west, east, mouth, open) in mouths {
            if mouth[1] > 0.0 && lower {
                continue;
            }
            let gap: &[[f32; 2]] = if open { &[[mouth[0], 9.6]] } else { &[] };
            partition(m, Mat::Cream, [west, mouth[1]], [east, mouth[1]], floor, ceiling, gap);
            if open {
                m.light(at([mouth[0], mouth[1] * 2.2]), ceiling - 0.8, 200_000.0, 20.0);
            }
        }
        // The side of the east court towards the food court, which is open there.
        partition(
            m,
            Mat::Cream,
            [72.0, 15.0],
            [100.0, 15.0],
            floor,
            ceiling,
            &[[85.0, 24.0]],
        );
    }
}

/// A table and two chairs.
fn table(m: &mut Model, [u, v]: [f32; 2], floor: f32) {
    m.solid(
        Mat::Trim,
        FRAME.rect([u - 0.45, v - 0.45, u + 0.45, v + 0.45]),
        floor + 0.72,
        floor + 0.76,
    );
    m.show(
        Mat::Charcoal,
        FRAME.rect([u - 0.05, v - 0.05, u + 0.05, v + 0.05]),
        floor,
        floor + 0.72,
    );
    for u in [u - 0.85, u + 0.85] {
        m.show(
            Mat::Charcoal,
            FRAME.rect([u - 0.22, v - 0.22, u + 0.22, v + 0.22]),
            floor + 0.42,
            floor + 0.48,
        );
        m.show(
            Mat::Charcoal,
            FRAME.rect([u - 0.04, v - 0.04, u + 0.04, v + 0.04]),
            floor,
            floor + 0.42,
        );
    }
}

/// The food court wing, with its lanterns of glass and the carousel's place upstairs.
fn food_court(m: &mut Model) {
    for (floor, ceiling) in STOREYS {
        let upper = floor == UPPER;
        for u in [61.0, 65.0, 90.0, 95.0] {
            for v in [24.0, 30.0, 36.0, 42.0, 48.0] {
                if !(upper && u < 70.0) {
                    table(m, [u, v], floor);
                }
            }
        }
        for v in [20.0, 58.0] {
            m.light(at([78.0, v]), ceiling - 0.8, 260_000.0, 18.0);
        }
        for u in [62.0, 94.0] {
            m.light(at([u, 38.0]), ceiling - 0.8, 220_000.0, 17.0);
        }
        // Restrooms in the south-west corner.
        partition(
            m,
            Mat::PaleBlue,
            [57.0, 54.0],
            [70.0, 54.0],
            floor,
            ceiling,
            &[[60.0, 1.4], [66.0, 1.4]],
        );
        partition(m, Mat::PaleBlue, [63.5, 54.0], [63.5, 66.0], floor, ceiling, &[]);
        partition(m, Mat::PaleBlue, [70.0, 54.0], [70.0, 66.0], floor, ceiling, &[]);
        m.sign(
            "RESTROOMS",
            Mat::SignGlow,
            at([63.5, 53.8]),
            floor + 3.5,
            -FRAME.v,
            0.05,
        );
        // Food counters along the east side.
        for (i, name) in ["PIZZA", "WOK", "SUBS", "GRILL"].into_iter().enumerate() {
            let v = 18.0 + i as f32 * 11.0;
            m.solid(Mat::Buff, FRAME.rect([97.0, v, 97.6, v + 8.0]), floor, floor + 1.1);
            m.solid(Mat::Trim, FRAME.rect([99.0, v + 8.5, 99.6, v + 9.0]), floor, ceiling);
            m.sign(name, Mat::SignGlow, at([99.4, v + 4.0]), floor + 3.0, -FRAME.u, 0.08);
        }
    }
    // The buffet that is upstairs now.
    m.sign(
        "OLE TIMES COUNTRY BUFFET",
        Mat::SignGlow,
        at([57.3, 36.0]),
        UPPER + 3.4,
        FRAME.u,
        0.07,
    );
    for v in [26.0, 32.0, 38.0] {
        m.solid(Mat::Pine, FRAME.rect([59.0, v, 62.0, v + 1.4]), UPPER, UPPER + 0.95);
    }
    // The round floor where the carousel stood.
    let ring: Vec<[f32; 2]> = (0..16)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            [85.0 + 6.0 * a.cos(), 58.0 + 6.0 * a.sin()]
        })
        .collect();
    m.show(Mat::Maroon, FRAME.outline(&ring), UPPER, UPPER + 0.02);
}

/// The elevator's shaft, which nobody can ride.
fn elevator(m: &mut Model) {
    m.solid(
        Mat::Steel,
        FRAME.rect([-39.0, -30.8, -35.0, -27.0]),
        LOWER,
        HIGH_CEILING,
    );
    for floor in [LOWER, UPPER] {
        m.show(
            Mat::Charcoal,
            FRAME.rect([-38.0, -27.0, -36.0, -26.95]),
            floor,
            floor + 2.4,
        );
        m.sign(
            "ELEVATOR",
            Mat::SignGlow,
            at([-37.0, -26.9]),
            floor + 2.8,
            FRAME.v,
            0.04,
        );
        m.sign(
            "RESTROOMS",
            Mat::SignGlow,
            at([-47.0, -11.8]),
            floor + 3.6,
            FRAME.v,
            0.05,
        );
    }
}

/// Lamps and panels of light in a grid over a large floor.
fn lamps(m: &mut Model, [u0, v0, u1, v1]: [f32; 4], ceiling: f32) {
    let count = |span: f32| (span / 20.0).ceil() as i32;
    for i in 0..count(u1 - u0) {
        for j in 0..count(v1 - v0) {
            let u = u0 + (u1 - u0) * (i as f32 + 0.5) / count(u1 - u0) as f32;
            let v = v0 + (v1 - v0) * (j as f32 + 0.5) / count(v1 - v0) as f32;
            m.light(at([u, v]), ceiling - 0.8, 420_000.0, 22.0);
            m.show(
                Mat::SignGlow,
                FRAME.rect([u - 1.2, v - 0.3, u + 1.2, v + 0.3]),
                ceiling - 0.04,
                ceiling,
            );
        }
    }
}

/// Rounds of clothes racks over a sales floor.
fn racks(m: &mut Model, [u0, v0, u1, v1]: [f32; 4], floor: f32, cloths: &[Mat]) {
    let mut n = 0;
    let mut v = v0;
    while v < v1 {
        let mut u = u0;
        while u < u1 {
            m.solid(
                Mat::Steel,
                FRAME.rect([u, v, u + 3.0, v + 0.08]),
                floor + 1.45,
                floor + 1.5,
            );
            m.solid(
                cloths[n % cloths.len()],
                FRAME.rect([u + 0.1, v - 0.25, u + 2.9, v + 0.33]),
                floor + 0.55,
                floor + 1.42,
            );
            n += 1;
            u += 6.0;
        }
        v += 4.0;
    }
}

/// The west store: county offices below, and Burlington above.
fn west_store(m: &mut Model) {
    // Below: a hall from the concourse to the west door, with offices and courtrooms off it.
    partition(
        m,
        Mat::Cream,
        [-202.0, -8.0],
        [-131.0, -8.0],
        LOWER,
        LOW_CEILING,
        &[[-145.0, 2.4], [-175.0, 2.4]],
    );
    partition(
        m,
        Mat::Cream,
        [-202.0, 8.0],
        [-131.0, 8.0],
        LOWER,
        LOW_CEILING,
        &[[-145.0, 2.4], [-180.0, 2.4]],
    );
    partition(m, Mat::Cream, [-162.0, -59.0], [-162.0, -8.0], LOWER, LOW_CEILING, &[]);
    partition(m, Mat::Cream, [-166.0, 8.0], [-166.0, 47.0], LOWER, LOW_CEILING, &[]);
    for (name, u, v, out) in [
        ("BOARD OF ELECTIONS MB101", -145.0, -7.7, FRAME.v),
        ("MAGISTRATE COURT", -175.0, -7.7, FRAME.v),
        ("REGIONAL COMMISSION", -145.0, 7.7, -FRAME.v),
        ("COMMUNITY ROOM", -180.0, 7.7, -FRAME.v),
    ] {
        m.sign(name, Mat::SignGlow, at([u, v]), 3.6, out, 0.045);
    }
    // The elections office: a long counter, and voting booths behind.
    m.solid(Mat::Pine, FRAME.rect([-158.0, -18.0, -137.0, -17.0]), 0.0, 1.1);
    for u in (-157..-136).step_by(4) {
        for v in [-30.0, -38.0, -46.0] {
            m.solid(Mat::Navy, FRAME.rect([u as f32, v, u as f32 + 1.2, v + 0.1]), 0.9, 1.7);
            m.show(
                Mat::Steel,
                FRAME.rect([u as f32 + 0.55, v, u as f32 + 0.65, v + 0.1]),
                0.0,
                0.9,
            );
        }
    }
    // Two courtrooms: a raised bench, tables, and rows of seats.
    partition(
        m,
        Mat::Cream,
        [-202.0, -34.0],
        [-162.0, -34.0],
        LOWER,
        LOW_CEILING,
        &[[-168.0, 1.4]],
    );
    for (top, deep) in [(-59.0, 25.0), (-34.0, 26.0)] {
        m.solid(Mat::Bark, FRAME.rect([-201.0, top + 8.0, -199.5, top + 17.0]), 0.0, 1.3);
        for v in [top + 8.0, top + 16.0] {
            m.solid(Mat::Pine, FRAME.rect([-195.0, v, -193.0, v + 1.0]), 0.0, 0.76);
        }
        for u in (-188..-166).step_by(2) {
            for (v0, v1) in [(top + 3.0, top + 11.0), (top + 14.0, top + deep - 3.0)] {
                m.solid(Mat::Bark, FRAME.rect([u as f32, v0, u as f32 + 0.5, v1]), 0.0, 0.5);
            }
        }
    }
    for u in (-196..-168).step_by(5) {
        for v in (14..44).step_by(5) {
            table(m, [u as f32, v as f32], LOWER);
        }
    }
    for u in (-160..-134).step_by(6) {
        for v in (16..42).step_by(6) {
            m.solid(
                Mat::Pine,
                FRAME.rect([u as f32, v as f32, u as f32 + 1.8, v as f32 + 0.9]),
                0.7,
                0.76,
            );
        }
    }
    // Above: Burlington's open floor, with tills by the concourse.
    racks(
        m,
        [-196.0, -54.0, -142.0, 40.0],
        UPPER,
        &[Mat::Navy, Mat::Maroon, Mat::Olive, Mat::PaleBlue, Mat::Plum, Mat::Teal],
    );
    for v in [-20.0, -16.0, -12.0] {
        m.solid(Mat::Trim, FRAME.rect([-138.0, v, -135.0, v + 1.0]), UPPER, UPPER + 1.05);
    }
    m.sign(
        "BURLINGTON",
        Mat::SignGlow,
        at([-130.8, -4.0]),
        UPPER + 4.0,
        FRAME.u,
        0.12,
    );
    m.sign(
        "BIBB COUNTY OFFICES",
        Mat::SignGlow,
        at([-130.8, -4.0]),
        4.0,
        FRAME.u,
        0.08,
    );
    for (_, ceiling) in STOREYS {
        lamps(m, [-202.0, -59.0, -131.0, 47.0], ceiling);
    }
}

/// One pickleball court, long along `v`, from its north-west corner: the colours, lines and net.
fn court(m: &mut Model, [u, v]: [f32; 2], floor: f32) {
    let (wide, long) = (6.1, 13.4);
    m.show(Mat::Navy, FRAME.rect([u, v, u + wide, v + long]), floor, floor + 0.015);
    // The kitchens, either side of the net.
    m.show(
        Mat::Green,
        FRAME.rect([u, v + long / 2.0 - 2.13, u + wide, v + long / 2.0 + 2.13]),
        floor,
        floor + 0.02,
    );
    for s in [0.0, wide - 0.05] {
        m.show(
            Mat::WhitePaint,
            FRAME.rect([u + s, v, u + s + 0.05, v + long]),
            floor,
            floor + 0.025,
        );
    }
    for d in [0.0, long / 2.0 - 2.13, long / 2.0 + 2.13, long - 0.05] {
        m.show(
            Mat::WhitePaint,
            FRAME.rect([u, v + d, u + wide, v + d + 0.05]),
            floor,
            floor + 0.025,
        );
    }
    for (a, b) in [(v, v + long / 2.0 - 2.13), (v + long / 2.0 + 2.13, v + long)] {
        m.show(
            Mat::WhitePaint,
            FRAME.rect([u + wide / 2.0 - 0.025, a, u + wide / 2.0 + 0.025, b]),
            floor,
            floor + 0.025,
        );
    }
    let net = v + long / 2.0;
    m.solid(
        Mat::Charcoal,
        FRAME.rect([u - 0.2, net - 0.02, u + wide + 0.2, net + 0.02]),
        floor + 0.35,
        floor + 0.88,
    );
    m.show(
        Mat::WhitePaint,
        FRAME.rect([u - 0.2, net - 0.03, u + wide + 0.2, net + 0.03]),
        floor + 0.86,
        floor + 0.92,
    );
}

/// The north store: a pickleball hall on both floors, with sixteen courts on each in four fours.
fn north_store(m: &mut Model) {
    for (floor, ceiling) in STOREYS {
        for (u, v) in [(-52.5, -134.0), (-18.0, -134.0), (-52.5, -100.0), (-18.0, -100.0)] {
            for i in 0..4 {
                court(m, [u + i as f32 * 7.6, v], floor);
            }
            // A low net fence past each four, seen through.
            rail(m, [u - 1.0, v + 17.0], [u + 30.0, v + 17.0], floor);
        }
        lamps(m, [-55.0, -140.0, 14.0, -55.0], ceiling);
        lamps(m, [-55.0, -55.0, 14.0, -31.0], ceiling);
    }
    // Upstairs, by the way in from the mall: the desk, the shop, the lounge and the lockers.
    m.solid(Mat::Pine, FRAME.rect([-12.0, -44.0, -4.0, -43.0]), UPPER, UPPER + 1.1);
    m.sign(
        "RHYTHM & RALLY",
        Mat::SignGlow,
        at([-9.0, -30.7]),
        UPPER + 4.0,
        FRAME.v,
        0.1,
    );
    m.sign("RHYTHM & RALLY", Mat::SignGlow, at([-9.0, -30.7]), 4.0, FRAME.v, 0.1);
    for u in [-50.0, -45.0, -40.0] {
        for v in [-50.0, -42.0] {
            table(m, [u, v], UPPER);
        }
    }
    for u in [2.0, 6.0, 10.0] {
        m.solid(Mat::Steel, FRAME.rect([u, -50.0, u + 0.6, -38.0]), UPPER, UPPER + 1.9);
    }
}

/// The south store, empty since 2020, and the east one, empty and waiting to come down.
fn empty_stores(m: &mut Model) {
    for (floor, ceiling) in STOREYS {
        for u in [-4.0, 18.0, 40.0] {
            for v in [40.0, 62.0, 90.0, 110.0] {
                m.solid(Mat::Trim, FRAME.rect([u, v, u + 0.6, v + 0.6]), floor, ceiling);
            }
        }
        for u in [115.0, 133.0, 150.0] {
            for v in [-46.0, -24.0, 20.0, 36.0] {
                m.solid(Mat::Trim, FRAME.rect([u, v, u + 0.6, v + 0.6]), floor, ceiling);
            }
        }
        // Fixtures that were left behind.
        for [u, v] in [
            [-10.0, 50.0],
            [30.0, 75.0],
            [45.0, 52.0],
            [120.0, -10.0],
            [145.0, 8.0],
            [125.0, 40.0],
        ] {
            m.solid(Mat::PaintGrey, FRAME.rect([u, v, u + 3.0, v + 0.8]), floor, floor + 1.2);
        }
        for (u, v) in [(2.0, 60.0), (30.0, 100.0), (120.0, 0.0), (148.0, -30.0)] {
            m.light(at([u, v]), ceiling - 0.8, 250_000.0, 24.0);
        }
    }
    m.sign("MACYS", Mat::PaintGrey, at([2.0, 21.8]), 9.3, -FRAME.v, 0.16);
    m.sign("JCPENNEY", Mat::PaintGrey, at([99.8, -4.0]), 9.3, -FRAME.u, 0.14);
}

pub fn build() -> Model {
    let mut m = Model::default();
    outside(&mut m);
    roofline(&mut m);
    floors(&mut m);
    wells(&mut m);
    partitions(&mut m);
    concourse(&mut m);
    shops(&mut m);
    food_court(&mut m);
    elevator(&mut m);
    west_store(&mut m);
    north_store(&mut m);
    empty_stores(&mut m);
    m
}
