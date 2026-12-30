//! The Willingham-Hill-O'Neal Cottage, 535 College Street: a low white cottage with an eight-sided bay at the left of its
//! front, a porch of iron lattice beside it, and a flat-topped roof with a row of iron spikes round the top.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/willingham-hill-oneal-cottage.md`.

mod outside;
mod porch;
mod roofs;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            house::*,
            kit::Model,
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0237"],
    address: "535 College St",
    evidence: &[
        Evidence {
            what: "Roofs, eaves, wings, chimneys and the red walks",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, porch and back",
            known: Known::Seen,
            from: "Photos of about 1970 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim, and the colours: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How deep the porch is, and the right end of it, which a hedge hides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Both sides. The iron fence at the street and the awnings of the old photos are left out",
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
    at: Vec2::new(-928.0, 524.5),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        roofs::draw(s);
        porch::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([-8.5, -18.5, 6.5, 0.5]), 1);
        for walk in &WALKS {
            s.lay(tile, Mat::RedPaver, &SITE.outline(walk), 2);
        }
    },
};

const PAINT: Paint = Paint {
    trim: C(0xf0ede5),
    shade: C(0xd8d3c8),
    shutter: C(0x1f2925),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const LINE: Ink = C(0xcfcabf);
const IRON: Ink = C(0x1d2021);
const ROOF: Ink = C(0x6f5a4f);

const FOOT: f32 = 33.2;
const FLOOR: f32 = 35.15;
/// Where the main roof starts, and the wall behind the porch ends.
const EAVES: f32 = 38.15;

/// The walls: `[u0, v0, u1, v1]`.
const HOUSE: [f32; 4] = [-7.5, 2.2, 4.1, 10.8];
const REAR: [f32; 4] = [-7.5, 10.8, 4.1, 18.4];
const HIP: [f32; 4] = [-7.5, 18.4, -2.2, 20.3];
const BACK: [f32; 4] = [-7.5, 20.3, -2.8, 27.0];
const GLAZED: [f32; 4] = [-2.8, 20.3, -0.6, 23.1];
/// The bay, from its left end round to its right.
const BAY: [[f32; 2]; 6] = [
    [-7.35, 2.2],
    [-7.35, 1.4],
    [-5.95, -0.1],
    [-3.75, -0.1],
    [-2.35, 1.4],
    [-2.35, 2.2],
];
const PORCH: [f32; 4] = [-2.35, 0.0, 4.1, 2.2];
const DOOR: f32 = -1.35;

const WALKS: [[[f32; 2]; 4]; 5] = [
    [[-11.6, -19.3], [-9.8, -19.3], [-7.6, -10.4], [-9.2, -10.4]],
    [[-9.2, -10.4], [-7.6, -10.4], [-2.4, -4.0], [-3.6, -3.2]],
    [[5.4, -19.6], [7.0, -19.6], [6.6, -10.4], [5.0, -10.4]],
    [[5.0, -10.4], [6.6, -10.4], [0.6, -3.0], [-1.6, -4.0]],
    [[-3.6, -3.2], [-1.6, -4.2], [0.6, -3.0], [-0.5, -0.6]],
];
const BUSHES: [[f32; 3]; 7] = [
    [-6.9, -0.4, 0.6],
    [-5.6, -0.8, 0.55],
    [-4.2, -0.8, 0.5],
    [0.6, -0.65, 0.5],
    [1.8, -0.65, 0.5],
    [3.0, -0.65, 0.55],
    [4.6, -0.6, 0.7],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-918.5, 520.0, -106.0));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan, top| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall: WHITE,
        look: Look::Blank,
    };
    let mut all: Vec<_> = [
        (HOUSE, EAVES),
        (REAR, EAVES),
        (HIP, EAVES),
        (BACK, 37.2),
        (GLAZED, 37.1),
    ]
    .map(|(plan, top)| block(SITE.plan(plan), top))
    .into();
    all.push(block(SITE.outline(&BAY), EAVES));
    all
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(SITE.plan(PORCH), FLOOR, 0.1, Mat::Trim, Mat::Trim);
    m.solid(Mat::RedBrick, SITE.plan(PORCH), FOOT, FLOOR - 0.1);
    let foot = SITE.at(DOOR, -0.75);
    steps(
        &mut m,
        foot,
        SITE.at(DOOR, PORCH[1]),
        1.5,
        [map::ground(foot), FLOOR],
        Mat::RedBrick,
    );
    let foot = SITE.at(0.0, REAR[3] + 0.95);
    steps(
        &mut m,
        foot,
        SITE.at(0.0, REAR[3]),
        1.0,
        [map::ground(foot), 34.45],
        Mat::RedBrick,
    );
    m
});
