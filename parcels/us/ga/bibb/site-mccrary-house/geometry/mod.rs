//! The McCrary House, 320 Hydrolia Street: a white cottage that stands high over its corner, with a porch of turned posts
//! round almost all of it, under a steep roof with a flat top.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/mccrary-house.md`.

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
    address: "320 Hydrolia St",
    evidence: &[
        Evidence {
            what: "Roofs, eaves, porch, wing and terrace behind, chimneys and shrubs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front, both sides and part of the back",
            known: Known::Seen,
            from: "Photos of 1971 and 1972 in the National Register nomination",
        },
        Evidence {
            what: "The right porch ends sooner than in the photos: the survey shows no roof there",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim, and the colours: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The windows and doors of the wing behind, and its terrace's walls. The screens on the back porch are left out",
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
    at: Vec2::new(504.1, -1205.5),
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
        s.lay(tile, Mat::Lawn, &SITE.plan([-12.5, -4.0, 11.0, 17.0]), 1);
        for path in PATHS {
            s.lay(tile, Mat::Concrete, &SITE.plan(path), 2);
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
const ROOF: Ink = C(0x5d5c5a);
const DARK: Ink = C(0x22201f);

const FOOT: f32 = -1.0;
const FLOOR: f32 = 4.2;
/// Where the main roof starts, and where the porch roof meets the wall.
const EAVES: f32 = 8.55;
const LEAN: f32 = 7.95;

/// The walls: `[u0, v0, u1, v1]`. The strip at the right begins where the porch ends.
const HOUSE: [f32; 4] = [-6.2, 3.1, 6.9, 14.25];
const STRIP: [f32; 4] = [6.9, 9.7, 7.45, 17.2];
const WING: [f32; 4] = [1.8, 14.25, 6.9, 17.2];
const TERRACE: [f32; 4] = [1.8, 17.2, 7.45, 21.6];
/// The porch, at the front, the left, the back and the right.
const DECKS: [[f32; 4]; 4] = [
    [-8.3, 0.9, 9.2, 3.1],
    [-8.3, 3.1, -6.2, 14.25],
    [-8.3, 14.25, 1.8, 16.3],
    [6.9, 3.1, 9.2, 9.7],
];
/// The middle of the steps and of the front door.
const MIDDLE: f32 = 0.8;
const PATHS: [[f32; 4]; 2] = [[-0.2, -4.4, 1.8, -1.1], [-12.5, 13.6, -8.6, 14.8]];
const BUSHES: [[f32; 3]; 8] = [
    [-2.2, -0.4, 1.1],
    [3.2, -0.4, 1.05],
    [5.2, 0.0, 0.65],
    [6.7, 0.0, 0.65],
    [10.6, 0.2, 1.1],
    [-9.9, 4.9, 1.3],
    [-9.6, 6.8, 1.0],
    [10.3, 5.0, 0.8],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(504.0, -1213.5, 179.0));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [
        (HOUSE, EAVES, WHITE),
        (STRIP, EAVES, WHITE),
        (WING, EAVES, WHITE),
        (TERRACE, FLOOR, M(Mat::RedBrick)),
    ]
    .map(|(plan, top, wall)| Block {
        plan: Cow::Owned(SITE.plan(plan)),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    })
    .into()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in DECKS {
        m.floor(SITE.plan(deck), FLOOR, 0.16, Mat::Concrete, Mat::Trim);
        m.solid(Mat::RedBrick, SITE.plan(deck), FOOT, FLOOR - 0.16);
    }
    let foot = SITE.at(MIDDLE, -1.2);
    steps(
        &mut m,
        foot,
        SITE.at(MIDDLE, DECKS[0][1]),
        1.7,
        [map::ground(foot), FLOOR],
        Mat::Concrete,
    );
    m
});
