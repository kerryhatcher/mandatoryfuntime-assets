//! The Emerson-Holmes Building at 564 and 566 Mulberry Street, "the Brown Stone Front": a dentist's house and shop of
//! 1859, with three rows of arches, an iron balcony, and a low gable.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/emerson-holmes-building.md`.

mod front;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        campus::{self, Block, Look},
        kit::Model,
        outdoors::rect,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0272"],
    address: "564 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline, front wall, gable, roof, chimney, and the parts behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, 2012, and the Historic American Buildings Survey, GA-195, 1936",
        },
        Evidence {
            what: "East wall is blank",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls and windows of the parts behind",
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
    at: Vec2::new(85.0, 9.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xd6d6d2));
        front::draw(s);
        behind(s);
        MODEL.draw(s);
    },
    ground: |_, _| {},
};

const STONE: Ink = C(0x6e3335);
const DEEP: Ink = C(0x55272a);
const CREAM: Ink = C(0xd9c095);
const TAN: Ink = C(0xb99c7e);
const GREY: Ink = C(0x8d8580);
const FOOT: f32 = -3.0;
const NORTH: f32 = -3.1;
const WEST: f32 = 80.95;
const EAST: f32 = 89.1;
const BACK: f32 = 19.2;
const MIDDLE: f32 = 85.0;
const HALF: f32 = 4.08;
const ROOF: f32 = 13.85;
/// The foot of the doors, and the height of the peak and of the ends of the gable.
const SILL: f32 = -0.86;
const PEAK: f32 = 14.85;
const ENDS: f32 = 14.05;

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: [f32; 4], top: f32, wall: Ink| Block {
        plan: Cow::Owned(rect(plan)),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    };
    vec![
        block([WEST, NORTH, EAST, BACK], ROOF, STONE),
        block([EAST, 12.6, 93.1, 18.5], 13.15, GREY),
        block([83.0, BACK, 88.4, 21.6], 9.3, STONE),
        block([83.0, 21.6, 88.4, 29.6], 5.4, GREY),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (u, number) in [(-front::SIDE, "564"), (front::SIDE, "566")] {
        m.sign(
            number,
            Mat::Metal,
            vec2(MIDDLE - u, NORTH - 0.085),
            0.02,
            Vec2::NEG_Y,
            0.018,
        );
    }
    m
});

/// The front: `u` is measured from the middle, to the west.
fn north() -> Face {
    Face::new(Vec3::new(MIDDLE, 0.0, NORTH), Vec3::NEG_Z)
}

/// The walls along the edges of the roof, chimneys, and the windows at the back.
fn behind(s: &mut Scene) {
    for x in [[WEST, WEST + 0.35], [EAST - 0.35, EAST]] {
        cube(s, STONE, x, [ROOF - 0.1, 14.2], [NORTH + 0.35, BACK]);
        cube(
            s,
            GREY,
            [x[0] - 0.03, x[1] + 0.03],
            [14.2, 14.27],
            [NORTH + 0.38, BACK + 0.03],
        );
    }
    for (x, z, top) in [
        ([EAST - 0.5, EAST + 0.1], [9.9, 11.3], 15.3),
        ([EAST - 0.45, EAST + 0.1], [-1.9, -0.9], 14.8),
        ([WEST, WEST + 0.45], [-2.4, -1.5], 15.3),
    ] {
        cube(s, STONE, x, [ROOF - 0.2, top], z);
        cube(
            s,
            DEEP,
            [x[0] - 0.05, x[1] + 0.05],
            [top - 0.05, top + 0.1],
            [z[0] - 0.05, z[1] + 0.05],
        );
    }
    for (x, z) in [(84.0, 5.6), (87.0, 5.6)] {
        cube(
            s,
            C(0x55585a),
            [x - 0.7, x + 0.7],
            [ROOF, ROOF + 0.25],
            [z - 0.6, z + 0.6],
        );
    }
    let plain = |s: &mut Scene, f: Face, [foot, top]: [f32; 2]| {
        slab(s, CREAM, f, [-0.55, 0.55], [foot, top], [0.0, 0.05]);
        panel(s, M(Mat::Glass), f, [-0.46, 0.46], [foot + 0.09, top - 0.09], 0.06);
        slab(
            s,
            CREAM,
            f,
            [-0.46, 0.46],
            [(foot + top) / 2.0 - 0.03, (foot + top) / 2.0 + 0.03],
            [0.05, 0.08],
        );
    };
    for x in [82.2, 84.4, 87.0] {
        plain(s, Face::new(Vec3::new(x, 0.0, BACK), Vec3::Z), [10.2, 12.2]);
    }
    for z in [23.6, 27.4] {
        for storey in [[0.2, 1.9], [2.9, 4.6]] {
            plain(s, Face::new(Vec3::new(88.4, 0.0, z), Vec3::X), storey);
        }
    }
    for storey in [[4.6, 6.4], [8.6, 10.6]] {
        plain(s, Face::new(Vec3::new(93.1, 0.0, 15.6), Vec3::X), storey);
    }
    let f = Face::new(Vec3::new(93.1, 0.0, 15.6), Vec3::X);
    slab(s, CREAM, f, [-0.6, 0.6], [FOOT, 1.55], [0.0, 0.05]);
    slab(s, DEEP, f, [-0.5, 0.5], [FOOT, 1.45], [0.05, 0.07]);
}
