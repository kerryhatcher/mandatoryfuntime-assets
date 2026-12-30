//! The Lassiter House, 315 College Street: a stuccoed house of the 1850s inside a great porch of eighteen fluted columns
//! with leafy heads, which Samuel Dunlap added in the 1900s. It is now the Robert McDuffie Center for Strings.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. The rooms are in `rooms.rs`; only
//! the low part at the back left is closed. Sources are in `docs/research/lassiter-house.md`.

mod outside;
mod porch;
mod rooms;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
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
    numbers: &["Q073-0091"],
    address: "315 College St",
    evidence: &[
        Evidence {
            what: "Roofs, cornice, rear wing and back parts, chimneys, and the piers under the columns at the right",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Porch, columns, frieze, front and part of both sides",
            known: Known::Seen,
            from: "Photos in the National Register nomination of 1971, one of them from the 1900s",
        },
        Evidence {
            what: "Eighteen columns",
            known: Known::Seen,
            from: "The National Register nomination says so. Eight are across the front, and six piers show at the right behind the corner, which leaves four for the left",
        },
        Evidence {
            what: "Sizes and places of windows and doors, and all trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours of the walls: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back as it is since the college repaired it: only its outline is known",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A hall with 60 seats downstairs, and rooms for teaching and practice upstairs",
            known: Known::Seen,
            from: "Mercer University's page on the center, 2026",
        },
        Evidence {
            what: "Where the walls, doors and stair are inside, and all furniture",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1060.0, 66.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        HOME.draw(s, &HOME_MODEL);

        porch::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([-13.0, -14.0, 12.3, 0.0]), 1);
        s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 2);
    },
};

const PAINT: Paint = Paint {
    trim: C(0xeeebe2),
    shade: C(0xd2cdc0),
    shutter: C(0x2a302e),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const STUCCO: Ink = C(0xe6e0d2);

const FOOT: f32 = 40.6;
const FLOOR: f32 = 43.5;
/// The top of the columns, the top of the cornice, and the eaves of the wing behind.
const CAPS: f32 = 51.05;
const TOP: f32 = 53.0;
const REAR_EAVES: f32 = 51.8;

/// The walls of the main part, `[u0, v0, u1, v1]`; of the room at the back of the left porch; and of the parts behind.
const HOUSE: [f32; 4] = [-7.6, 3.8, 8.3, 20.3];
const ROOM: [f32; 4] = [-10.9, 14.1, -7.6, 20.3];
const REAR: [f32; 4] = [-11.9, 20.3, 7.2, 28.2];
const BACK: [f32; 4] = [-7.2, 28.2, 6.9, 30.4];
const STAIR: [f32; 4] = [-5.0, 30.4, -0.4, 34.4];
const SHED: [f32; 4] = [-11.3, 28.2, -5.0, 33.8];

/// The floors of the porch: in front, at the right, and at the left.
const DECKS: [[f32; 4]; 3] = [
    [-11.3, 0.0, 12.0, 3.8],
    [8.3, 3.8, 12.0, 19.7],
    [-11.3, 3.8, -7.6, 14.1],
];
const DOOR: f32 = 0.3;
const WALK: [f32; 4] = [-2.0, -14.0, 2.8, -3.2];

const BUSHES: [[f32; 3]; 9] = [
    [-4.6, -0.9, 0.7],
    [-6.3, -0.9, 0.75],
    [-8.0, -0.9, 0.7],
    [-9.8, -0.9, 0.75],
    [5.3, -0.9, 0.7],
    [7.0, -0.9, 0.75],
    [8.7, -0.9, 0.7],
    [10.4, -0.9, 0.7],
    [-12.4, 3.0, 0.8],
];

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1049.0, 61.8, -105.0));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(SHED, 45.4)]
        .map(|(plan, top)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall: STUCCO,
            look: Look::Blank,
        })
        .into()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in DECKS {
        m.floor(SITE.plan(deck), FLOOR, 0.14, Mat::Concrete, Mat::Trim);
        m.solid(Mat::Trim, SITE.plan(deck), FOOT, FLOOR - 0.14);
    }

    let foot = SITE.at(0.4, -3.3);
    steps(
        &mut m,
        foot,
        SITE.at(0.4, 0.0),
        4.4,
        [map::ground(foot), FLOOR],
        Mat::Concrete,
    );
    m
});
