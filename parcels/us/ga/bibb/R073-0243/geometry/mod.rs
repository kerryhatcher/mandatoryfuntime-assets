//! The Old Macon Library at 652 Mulberry Street, now the Library Ballroom: red brick and rough granite of 1889, with a
//! turret over an open corner porch, and behind it the reading room with its round end and a row of small windows
//! along the roof.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/old-macon-library.md`.

mod front;
mod hall;
mod turret;

use std::{
    borrow::Cow,
    f32::consts::{FRAC_PI_4, PI, TAU},
    sync::LazyLock,
};

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        campus::{self, Block, Look},
        kit::Model,
        outdoors::{post_plan, rect, shrub},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0243"],
    address: "652 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, the row of windows along the roof, and the turret",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front and turret",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Library Ballroom, Macon, GA, US.jpg, and Vanishing Georgia, 2024",
        },
        Evidence {
            what: "East side, round end and corner porch",
            known: Known::Seen,
            from: "National Register of Historic Places, 73000610, photos of 1972",
        },
        Evidence {
            what: "Windows of the west side, and the low part behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-68.6, 10.0),

    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        turret::draw(s);
        hall::draw(s);
        MODEL.draw(s);
        for p in bushes() {
            shrub(s, p, 0.36, Mat::FreshLeaf);
        }
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Concrete, &rect(WALK), 2);
        s.lay(tile, Mat::Mulch, &rect(BED), 2);
    },
};

const BRICK: Ink = C(0xa9402b);
const DARK: Ink = C(0x8a3323);
const GRANITE: Ink = C(0xb3ab9b);
const PALE: Ink = C(0xc6bfb0);
const WHITE: Ink = C(0xf0efe9);
const SLATE: Ink = C(0x5d645e);
const TIN: Ink = C(0x5f8783);
const PIPE: Ink = C(0x2a2523);
const FOOT: f32 = -3.4;

/// The sides of the building, its front, and where the front part ends and the reading room begins.
const WEST: f32 = -74.1;
const EAST: f32 = -63.1;
const NORTH: f32 = -2.9;
const JOINT: f32 = 6.4;
/// The middle of the round end, and its radius.
const ROUND: [f32; 2] = [-68.6, 21.9];
const RADIUS: f32 = 5.5;
/// The recess of the corner porch: its inner corner. It is open up to `LINTEL`.
const PORCH: [f32; 2] = [-66.1, -0.7];
const LINTEL: f32 = 2.75;
const FLOOR: f32 = -1.62;

const EAVES: f32 = 10.45;
const HALL_EAVES: f32 = 8.7;
const BACK: [f32; 4] = [-75.1, 25.0, -71.0, 28.4];

const WALK: [f32; 4] = [-66.7, -5.6, -62.8, NORTH];
const BED: [f32; 4] = [-74.2, -5.4, -66.7, NORTH];

/// Places on the round end, from the east side to the west.
fn round_end(radius: f32, steps: usize) -> impl Iterator<Item = [f32; 2]> {
    (0..=steps)
        .map(move |i| PI * i as f32 / steps as f32)
        .map(move |a| [ROUND[0] + radius * a.cos(), ROUND[1] + radius * a.sin()])
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, foot: f32, top: f32| Block {
        plan: Cow::Owned(plan),
        foot,
        top,
        wall: BRICK,
        look: Look::Blank,
    };
    let low = vec![
        [WEST, NORTH],
        [WEST, JOINT],
        [EAST, JOINT],
        [EAST, PORCH[1]],
        [PORCH[0], PORCH[1]],
        [PORCH[0], NORTH],
    ];
    // Over the porch the corner is cut off, inside the round turret.
    let high = vec![
        [WEST, NORTH],
        [WEST, JOINT],
        [EAST, JOINT],
        [EAST, turret::CUT[1]],
        [turret::CUT[0], NORTH],
    ];
    let hall = [[EAST, JOINT]]
        .into_iter()
        .chain(round_end(RADIUS, 20))
        .chain([[WEST, JOINT]])
        .collect();
    vec![
        block(low, FOOT, LINTEL),
        block(high, LINTEL, EAVES),
        block(hall, FOOT, HALL_EAVES),
        block(rect(BACK), FOOT, 6.6),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(
        rect([PORCH[0], NORTH - 0.25, EAST + 0.25, PORCH[1] + 0.02]),
        FLOOR,
        0.12,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.show(
        Mat::Concrete,
        rect([PORCH[0], NORTH - 0.25, EAST + 0.25, PORCH[1]]),
        FOOT,
        FLOOR - 0.12,
    );
    // The iron column that carries the turret.
    m.solid(Mat::Trim, post_plan(turret::COLUMN, 0.13), FLOOR, 1.7);
    m
});

fn bushes() -> impl Iterator<Item = Vec2> {
    (0..7).map(|i| vec2(-73.6 + i as f32 * 0.98, if i % 2 == 0 { -4.6 } else { -4.0 }))
}

fn north() -> Face {
    Face::new(Vec3::new(0.0, 0.0, NORTH), Vec3::NEG_Z)
}
fn east() -> Face {
    Face::new(Vec3::new(EAST, 0.0, 0.0), Vec3::X)
}
/// A place on the front is `-x` along `north()`, and one on the east side is `-z` along `east()`.
fn span(a: f32, b: f32) -> [f32; 2] {
    [(-a).min(-b), (-a).max(-b)]
}

/// A tall sash window in white, with a sill of stone.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.09, u + half + 0.09],
        [foot - 0.03, top + 0.08],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - half, u + half], [foot + 0.05, top], 0.06);
    let middle = (foot + top) / 2.0;
    slab(
        s,
        WHITE,
        f,
        [u - half, u + half],
        [middle - 0.035, middle + 0.035],
        [0.06, 0.085],
    );
}

/// A sash window with a round head.
fn arched(s: &mut Scene, f: Face, u: f32, half: f32, [foot, spring]: [f32; 2]) {
    let line = |more: f32| -> Vec<[f32; 2]> {
        [[u - half - more, foot]]
            .into_iter()
            .chain(arch(u, half + more, spring, half + more, 8))
            .chain([[u + half + more, foot]])
            .collect()
    };
    poly(s, M(Mat::Glass), f, &line(0.0), 0.04);
    band(s, WHITE, f, &line(-0.01), &line(0.1), [0.0, 0.08]);
    let middle = (foot + spring) / 2.0 + 0.15;
    slab(
        s,
        WHITE,
        f,
        [u - half, u + half],
        [middle - 0.035, middle + 0.035],
        [0.04, 0.075],
    );
}

/// Rough stones in courses over part of a wall.
fn ashlar(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2], d: f32) {
    let rows = ((high - low) / 0.42).round().max(1.0) as usize;
    let tall = (high - low) / rows as f32;
    slab(s, PALE, f, [u0, u1], [low, high], [0.0, d]);
    let count = ((u1 - u0) / 0.8).round().max(1.0) as usize;
    let long = (u1 - u0) / count as f32;
    for row in 0..rows {
        let v = low + row as f32 * tall;
        let shift = if row % 2 == 0 { 0.0 } else { long / 2.0 };
        for i in 0..=count {
            let (a, b) = (
                (u0 + i as f32 * long - shift).max(u0),
                (u0 + (i + 1) as f32 * long - shift).min(u1),
            );
            if b - a > 0.1 {
                slab(
                    s,
                    GRANITE,
                    f,
                    [a + 0.02, b - 0.02],
                    [v + 0.02, v + tall - 0.02],
                    [d, d + 0.03 + 0.02 * ((i + row) % 3) as f32],
                );
            }
        }
    }
}
