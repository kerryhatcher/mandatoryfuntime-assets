//! The Munroe-Dunlap-Snow House, 920 High Street: a white cottage with a gabled stoop in the middle of a long porch that is
//! full of cut wood: scalloped arches, brackets, and rails with pierced panels.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/munroe-dunlap-snow-house.md`.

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
    address: "920 High St",
    evidence: &[
        Evidence {
            what: "Which house it is: the geocoder puts 920 further east, but only this roof fits the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Roofs, eaves, wing behind and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, porch and back",
            known: Known::Seen,
            from: "Photos of 1969 and 1971 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim, and the colours: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Both sides. The awnings and the white wall in front of the old photos are left out",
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
    at: Vec2::new(-560.0, 537.0),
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
        s.lay(tile, Mat::Lawn, &SITE.plan([-7.5, -16.5, 8.5, 0.5]), 1);
        s.lay(tile, Mat::RedPaver, &SITE.outline(&WALK), 2);
    },
};

const PAINT: Paint = Paint {
    trim: C(0xf0ede5),
    shade: C(0xd8d3c8),
    shutter: C(0x1e2724),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const LINE: Ink = C(0xcfcabf);
const ROOF: Ink = C(0x62656a);

const FOOT: f32 = 26.3;
const FLOOR: f32 = 30.7;
/// The beam of the porch, and its eaves.
const BEAM: f32 = 33.15;
const EAVES: f32 = 33.85;

/// The walls: `[u0, v0, u1, v1]`. Behind the cottage the ground falls, and the wing there has two storeys.
const HOUSE: [f32; 4] = [-6.9, 1.9, 7.1, 12.0];
const WING: [f32; 4] = [-6.9, 12.0, 3.6, 18.3];
const PORCH: [f32; 4] = [-6.7, 0.0, 6.9, 1.9];
const STOOP: [f32; 4] = [-2.4, -1.5, 2.7, 0.0];
/// The middle of the stoop and of the front door.
const MIDDLE: f32 = 0.15;
const WALK: [[f32; 2]; 5] = [[-0.9, -3.2], [1.0, -3.2], [9.5, -4.6], [9.5, -6.2], [-0.9, -4.6]];

const BUSHES: [[f32; 3]; 8] = [
    [-2.1, -2.3, 0.6],
    [2.3, -2.3, 0.6],
    [-3.6, -0.8, 0.6],
    [-5.2, -0.8, 0.65],
    [-6.8, -0.9, 0.6],
    [3.8, -0.8, 0.6],
    [5.3, -0.8, 0.65],
    [7.0, -0.9, 0.6],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-559.7, 529.0, 182.6));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(HOUSE, 34.4), (WING, 34.1)]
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
    for deck in [PORCH, STOOP] {
        m.floor(SITE.plan(deck), FLOOR, 0.12, Mat::Trim, Mat::Trim);
        m.solid(Mat::RedBrick, SITE.plan(deck), FOOT, FLOOR - 0.12);
    }
    let foot = SITE.at(MIDDLE, -3.3);
    steps(
        &mut m,
        foot,
        SITE.at(MIDDLE, STOOP[1]),
        1.5,
        [map::ground(foot), FLOOR],
        Mat::RedBrick,
    );
    m
});
