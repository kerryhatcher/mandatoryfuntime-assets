//! The Rock Rogers House, 331 College Street: a wide white house of the 1840s in the Italian manner, with a brick walk, a
//! porch across its front and round its right side, and paired brackets under its deep eaves.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/rock-rogers-house.md`.

mod outside;
mod porch;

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
    numbers: &["Q073-0090"],
    address: "331 College St",
    evidence: &[
        Evidence {
            what: "Roofs, eaves, porch roof, rear rooms, cottage wing and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Porch, front door, steps, brackets, right part of the front, and the back",
            known: Known::Seen,
            from: "Photos in the National Register nomination of 1971",
        },
        Evidence {
            what: "The brick walk and the piers beside the steps",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim, and how far the porch goes along the right side",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours of the walls, shutters and door: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The left side, and the walls of the rear rooms and the wing that the photos do not show",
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
    at: Vec2::new(-1050.0, 96.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        porch::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([-10.5, -17.0, 11.5, 0.0]), 1);
        for path in [WALK, CROSS] {
            s.lay(tile, Mat::RedPaver, &SITE.plan(path), 2);
        }
    },
};

const PAINT: Paint = Paint {
    trim: C(0xeceae3),
    shade: C(0xd3d0c7),
    shutter: C(0x1f2624),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const LINE: Ink = C(0xcac7bd);
const BRICK: Ink = M(Mat::RedBrick);

const FOOT: f32 = 41.2;
const FLOOR: f32 = 43.6;
/// The beam of the porch, its roof, and the eaves of the house.
const BEAM: f32 = 47.2;
const LOW: f32 = 48.0;
const EAVES: f32 = 51.95;

/// The parts, as `[u0, v0, u1, v1]`: the main one of two storeys, and the low ones beside and behind it.
const HOUSE: [f32; 4] = [-8.5, 2.5, 5.4, 14.6];
const ROOM: [f32; 4] = [5.4, 12.2, 9.6, 14.6];
const REAR: [f32; 4] = [-8.5, 14.6, 9.6, 17.4];
const PANTRY: [f32; 4] = [-6.8, 17.4, -1.6, 19.2];
const LINK: [f32; 4] = [5.6, 17.4, 9.8, 22.4];
const WING: [f32; 4] = [5.6, 22.4, 11.0, 32.0];

const PORCH: [f32; 4] = [-9.0, 0.0, 8.0, 2.5];
const SIDE: [f32; 4] = [5.4, 2.5, 8.0, 12.2];
const DOOR: f32 = -1.4;
const WALK: [f32; 4] = [-2.9, -17.0, 0.1, -1.9];
const CROSS: [f32; 4] = [-7.0, -2.6, 4.2, -1.9];

const BUSHES: [[f32; 3]; 8] = [
    [-8.4, -0.8, 0.6],
    [-6.9, -0.8, 0.65],
    [-5.3, -0.8, 0.6],
    [2.6, -0.8, 0.6],
    [4.2, -0.8, 0.65],
    [6.0, -0.8, 0.6],
    [8.9, 3.4, 0.6],
    [8.9, 7.4, 0.65],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1042.85, 94.1, -104.04));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [
        (HOUSE, EAVES - 0.1),
        (ROOM, 48.3),
        (REAR, 47.4),
        (PANTRY, 47.0),
        (LINK, 47.0),
        (WING, 47.2),
    ]
    .map(|(plan, top)| Block {
        plan: Cow::Owned(SITE.plan(plan)),
        foot: FOOT,
        top,
        wall: WHITE,
        look: Look::Blank,
    })
    .into()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    // The boards lie on brick piers with lattice between them, which stand a little further in.
    for (deck, inner) in [(PORCH, [-8.85, 0.15, 7.85, 2.5]), (SIDE, [5.4, 2.5, 7.85, 12.2])] {
        m.floor(SITE.plan(deck), FLOOR, 0.16, Mat::Trim, Mat::Trim);
        m.solid(Mat::Charcoal, SITE.plan(inner), FOOT, FLOOR - 0.16);
    }
    let foot = SITE.at(DOOR, -2.2);
    steps(
        &mut m,
        foot,
        SITE.at(DOOR, 0.0),
        2.6,
        [map::ground(foot), FLOOR],
        Mat::RedBrick,
    );
    m
});
