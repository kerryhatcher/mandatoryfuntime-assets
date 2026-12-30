//! 665 Poplar Street: a garden between two old stores, lower than the pavement, with a fountain on a terrace of eight sides.
//!
//! The ground is that of the survey. Sources are in `docs/research/poplar-st-665.md`.

use glam::{IVec2, Vec2, Vec3};

use crate::{
    city::{
        Mat, Scene,
        world::{outdoors::*, parcel::*},
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0404"],
    address: "665 Poplar St",
    evidence: &[
        Evidence {
            what: "Paths, terrace, fountain, beds and trees, and the metal roof at the back",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m, with heights from lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Colour of the wall on the street and that it has iron bars",
            known: Known::Seen,
            from: "The edge of the Bibb County tax assessor's photo of 661 Poplar Street, 16 June 2023",
        },
        Evidence {
            what: "Height of that wall, its gate, the fountain's shape, the benches, the plants, and the posts under the metal roof",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-84.5, 290.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(rect([WEST, 267.3, EAST - 0.4, 273.3]), 8.5)],

    contents: draw,
    ground,
};

const WEST: f32 = -95.0;
const EAST: f32 = -79.2;
/// The path from the gate to the back, and the middle of the terrace on it.
const PATH: [f32; 2] = [-87.9, -85.6];
const MIDDLE: Vec2 = Vec2::new(-86.7, 284.4);
const POOL: f32 = 0.85;
/// The path along the western beds.
const SIDE: [f32; 4] = [-92.1, 275.3, -90.2, 292.0];
/// The wall on the street and its piers. The gate is between the third and the fourth.
const STREET: f32 = 299.25;
const PIERS: [f32; 6] = [-94.8, -91.4, -88.15, -85.35, -82.4, -79.4];
/// Low walls that bend round the beds.
const EDGES: [&[Vec2]; 2] = [
    &[
        Vec2::new(-93.0, 275.7),
        Vec2::new(-92.45, 277.0),
        Vec2::new(-92.5, 278.8),
        Vec2::new(-92.9, 280.2),
    ],
    &[
        Vec2::new(-93.2, 289.0),
        Vec2::new(-92.85, 290.3),
        Vec2::new(-93.0, 292.0),
        Vec2::new(-93.3, 293.6),
    ],
];
const LAMPS: [Vec2; 2] = [Vec2::new(-88.6, 279.5), Vec2::new(-84.8, 290.6)];
/// Benches on the terrace: where, and which way they look.
const BENCHES: [(Vec2, Vec2); 2] = [
    (Vec2::new(-88.9, 284.4), Vec2::X),
    (Vec2::new(-84.5, 284.4), Vec2::NEG_X),
];
/// Where a tree stands, how tall it is, how wide, and its leaf.
const TREES: [(Vec2, f32, f32, Mat); 7] = [
    (Vec2::new(-91.0, 296.6), 6.4, 2.1, Mat::RedLeaf),
    (Vec2::new(-93.9, 296.2), 9.6, 1.5, Mat::DarkLeaf),
    (Vec2::new(-93.9, 291.0), 5.6, 1.6, Mat::OrangeLeaf),
    (Vec2::new(-93.8, 284.0), 7.6, 1.8, Mat::OrangeLeaf),
    (Vec2::new(-93.7, 275.0), 3.0, 1.5, Mat::Green),
    (Vec2::new(-81.8, 295.0), 4.6, 1.6, Mat::DarkLeaf),
    (Vec2::new(-81.6, 279.0), 4.2, 1.5, Mat::Green),
];
const SALMON: Mat = Mat::Coral;

fn posts() -> impl Iterator<Item = Vec2> {
    (0..5).map(|i| Vec2::new(-94.6 + 3.7 * i as f32, 273.0))
}

fn is_gate(i: usize) -> bool {
    i == 2
}

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Mulch, &rect([WEST, 273.3, EAST, STREET - 0.1]), 1);
    s.lay(tile, Mat::Concrete, &rect([WEST, 267.2, EAST - 0.3, 273.3]), 1);
    s.lay(tile, Mat::Concrete, &rect([PATH[0], 273.3, PATH[1], STREET + 0.2]), 2);
    s.lay(tile, Mat::Concrete, &rect(SIDE), 2);
    s.lay(tile, Mat::Concrete, &rect([SIDE[2], 283.4, MIDDLE.x, 285.4]), 2);
    s.lay(tile, Mat::Paver, &eight(2.75), 3);
}

/// The terrace: a square with its corners cut.
fn eight(half: f32) -> Vec<[f32; 2]> {
    let cut = half * 0.414;
    [
        (half, cut),
        (cut, half),
        (-cut, half),
        (-half, cut),
        (-half, -cut),
        (-cut, -half),
        (cut, -half),
        (half, -cut),
    ]
    .map(|(x, z)| (MIDDLE + Vec2::new(x, z)).into())
    .to_vec()
}

fn draw(s: &mut Scene) {
    street_wall(s);
    fountain(s);
    canopy(s);
    for w in EDGES.iter().flat_map(|line| line.windows(2)) {
        let (a, b) = (up(w[0], 0.12), up(w[1], 0.12));
        s.mat(SALMON).tilted_block(
            (a + b) / 2.0,
            (b - a).normalize(),
            Vec3::Y,
            Vec3::new(a.distance(b) + 0.12, 0.7, 0.3),
        );
    }
    for (p, way) in BENCHES {
        bench(s, p, way, Mat::BrownShingle);
    }
    for p in LAMPS {
        lantern(s, p);
    }
    for (p, tall, wide, leaf) in TREES {
        let stem = tall * 0.42;
        s.mat(Mat::Bark)
            .block(up(p, stem / 2.0 - 0.1), Vec3::X, Vec3::new(0.2, stem + 0.2, 0.2));
        for (i, (h, r)) in [(0.45, 0.85), (0.62, 1.0), (0.78, 0.8), (0.92, 0.5)]
            .into_iter()
            .enumerate()
        {
            let off = Vec2::from_angle(i as f32 * 2.4 + p.x) * wide * 0.18;
            s.mat(leaf)
                .tuft(up(p + off, tall * h), Vec3::new(wide * r, tall * 0.16, wide * r));
        }
    }
    // Shrubs along the paths, none on them.
    let row = |s: &mut Scene, x: f32, from: f32, to: f32, step: f32, size: f32| {
        let count = ((to - from) / step) as usize;
        for i in 0..=count {
            let p = Vec2::new(x + 0.12 * ((i * 5 % 3) as f32 - 1.0), from + step * i as f32);
            if (p - MIDDLE).abs().max_element() > 3.4 {
                shrub(
                    s,
                    p,
                    size * (0.9 + 0.1 * (i % 3) as f32),
                    [Mat::Green, Mat::DarkLeaf, Mat::Ivy][i % 3],
                );
            }
        }
    };
    row(s, -88.85, 274.4, 298.2, 1.15, 0.42);
    row(s, -84.7, 274.4, 298.2, 1.15, 0.42);
    row(s, -83.0, 275.0, 298.0, 1.7, 0.6);
    row(s, -80.4, 275.6, 298.0, 1.6, 0.7);
    row(s, -94.3, 277.4, 294.6, 1.9, 0.55);
}

/// The wall of plaster on Poplar Street, with iron bars between its piers and an open gate.
fn street_wall(s: &mut Scene) {
    for x in PIERS {
        let p = Vec2::new(x, STREET);
        s.mat(SALMON).block(up(p, 1.0), Vec3::X, Vec3::new(0.46, 2.4, 0.46));
        s.mat(Mat::Terracotta)
            .block(up(p, 2.25), Vec3::X, Vec3::new(0.58, 0.1, 0.58));
        s.mat(Mat::Terracotta)
            .block(up(p, 2.34), Vec3::X, Vec3::new(0.4, 0.08, 0.4));
    }
    for i in 0..PIERS.len() - 1 {
        let (a, b) = (PIERS[i] + 0.23, PIERS[i + 1] - 0.23);
        if is_gate(i) {
            // Its two leaves stand open, against the ends of the hedge.
            for x in [a + 0.03, b - 0.03] {
                bars(s, Vec2::new(x, STREET - 0.25), Vec2::new(x, STREET - 1.25), [0.1, 1.9]);
            }
            continue;
        }
        let (p, q) = (up(Vec2::new(a, STREET), 0.25), up(Vec2::new(b, STREET), 0.25));
        s.mat(SALMON).tilted_block(
            (p + q) / 2.0,
            (q - p).normalize(),
            Vec3::Y,
            Vec3::new(p.distance(q), 0.9, 0.26),
        );
        bars(s, Vec2::new(a, STREET), Vec2::new(b, STREET), [0.72, 1.9]);
    }
}

/// Slanting iron bars between two rails.
fn bars(s: &mut Scene, a: Vec2, b: Vec2, [low, high]: [f32; 2]) {
    let iron = Mat::Charcoal;
    let long = a.distance(b);
    for y in [low, high] {
        let (p, q) = (up(a, y), up(b, y));
        s.mat(iron).tilted_block(
            (p + q) / 2.0,
            (q - p).normalize(),
            Vec3::Y,
            Vec3::new(p.distance(q), 0.04, 0.03),
        );
    }
    let count = (long / 0.16) as usize;
    let lean = 2_usize;
    for i in 0..=count {
        let at = |i: usize| a.lerp(b, i as f32 / count as f32);
        let (p, q) = (up(at(i), low), up(at((i + lean).min(count)), high));
        s.mat(iron).tilted_block(
            (p + q) / 2.0,
            (q - p).normalize(),
            Vec3::Y.cross(Vec3::new(b.x - a.x, 0.0, b.y - a.y)).normalize(),
            Vec3::new(p.distance(q), 0.016, 0.016),
        );
    }
}

/// A pool with a stone rim, and a bowl on a stem in it.
fn fountain(s: &mut Scene) {
    let y = map::ground(MIDDLE);
    let ring = round(MIDDLE, POOL, 8);
    s.mat(Mat::Stone)
        .walls(&crate::city::world::kit::wound(ring.clone()), y - 0.2, y + 0.5);
    for i in 0..8 {
        let (a, b) = (Vec2::from(ring[i]), Vec2::from(ring[(i + 1) % 8]));
        let middle = (a + b) / 2.0;
        let inward = (MIDDLE - middle).normalize() * 0.1;
        let p = middle + inward;
        let along = (b - a).normalize();
        s.mat(Mat::Stone).block(
            Vec3::new(p.x, y + 0.53, p.y),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(a.distance(b), 0.08, 0.24),
        );
    }
    let at = |h: f32| Vec3::new(MIDDLE.x, y + h, MIDDLE.y);
    s.mat(Mat::Water).block(at(0.38), Vec3::X, Vec3::new(1.15, 0.04, 1.15));
    s.mat(Mat::Stone).block(at(0.7), Vec3::X, Vec3::new(0.2, 0.9, 0.2));
    s.mat(Mat::Stone).block(at(1.16), Vec3::X, Vec3::new(0.62, 0.08, 0.62));
    s.mat(Mat::Water).block(at(1.21), Vec3::X, Vec3::new(0.5, 0.03, 0.5));
    s.mat(Mat::Stone).block(at(1.36), Vec3::X, Vec3::new(0.12, 0.3, 0.12));
}

/// The red metal roof at the back, that leans on the building behind.
fn canopy(s: &mut Scene) {
    let (a, b) = (WEST, EAST - 0.45);
    let ([z0, y0], [z1, y1]) = ([267.32, 8.43], [273.35, 7.6]);
    roof(s, Mat::Maroon, &[[a, y0, z0], [a, y1, z1], [b, y1, z1], [b, y0, z0]]);
    let along = Vec3::new(0.0, y1 - y0, z1 - z0);
    let count = ((b - a) / 0.45) as usize;
    for i in 0..=count {
        let x = a + 0.03 + (b - a - 0.06) * i as f32 / count as f32;
        let middle = Vec3::new(x, (y0 + y1) / 2.0 + 0.02, (z0 + z1) / 2.0);
        s.mat(Mat::RedBrick).tilted_block(
            middle,
            along.normalize(),
            Vec3::X,
            Vec3::new(along.length(), 0.03, 0.04),
        );
    }
    let wide = b - a;
    s.mat(Mat::Cream).block(
        Vec3::new((a + b) / 2.0, y1 - 0.2, 273.05),
        Vec3::X,
        Vec3::new(wide, 0.3, 0.2),
    );
    s.mat(Mat::Cream).block(
        Vec3::new((a + b) / 2.0, y1 - 0.08, (z0 + z1) / 2.0),
        Vec3::X,
        Vec3::new(wide, 0.05, z1 - z0 - 0.3),
    );
    for p in posts() {
        let foot = map::ground(p) - 0.2;
        s.mat(Mat::Cream).block(
            Vec3::new(p.x, (foot + y1 - 0.34) / 2.0, p.y),
            Vec3::X,
            Vec3::new(0.2, y1 - 0.34 - foot, 0.2),
        );
    }
}
