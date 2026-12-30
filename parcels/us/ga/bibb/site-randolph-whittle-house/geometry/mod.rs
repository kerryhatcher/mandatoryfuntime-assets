//! The Randolph-Whittle House, 1231 Jefferson Terrace: a Greek Revival house of 1837 with a deep porch across its front
//! and a portico of fluted columns that steps forward from it. It once faced College Street, and was turned later.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can be walked into, but for the shed at the back. Sources are in
//! `docs/research/randolph-whittle-house.md` and `parcels/jefferson-ter-1231/research.md` in the research cache.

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
            house::{Paint, Sash, Site, balusters, doric, iron_rail, lantern, leaf, pillar, urn, window},
            kit::Model,
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "1231 Jefferson Ter",
    evidence: &[
        Evidence {
            what: "Roofs, eaves, portico and rear parts, right chimneys, and the wall at the street",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, portico, door, balcony, steps, left side and part of the back",
            known: Known::Seen,
            from: "Photos in the National Register nomination of 1971",
        },
        Evidence {
            what: "Four round columns across the portico, and one more behind each of its corners",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors, columns and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "White boards, black shutters, brown door, lamps and urns at the steps",
            known: Known::Seen,
            from: "Photo in a planning case of 2022, looked at only",
        },
        Evidence {
            what: "The right side, and the windows of the rear parts",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms of the first floor",
            known: Known::Seen,
            from: "Sketch in a planning case of 2026, not to scale, looked at only",
        },
        Evidence {
            what: "Hall upstairs with brown panels, chandelier, the head of the stair and doors with glass over them, and a room with a mantel between two windows",
            known: Known::Seen,
            from: "Photos in the planning case of 2026, looked at only",
        },
        Evidence {
            what: "Which side the parlour is on, where the walls between the rooms are, the other rooms upstairs, and the way of the stair",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1019.0, 266.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        porch::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
        HOME.draw(s, &HOME_MODEL);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([-11.0, -13.9, 11.0, 23.0]), 1);
        s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 2);
    },
};

const PAINT: Paint = Paint {
    trim: C(0xeae7de),
    shade: C(0xd2cec3),
    shutter: C(0x20282a),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const LINE: Ink = C(0xc9c5ba);

const FOOT: f32 = 34.6;
const FLOOR: f32 = 38.85;
/// The top of the columns, and the eaves.
const CAPS: f32 = 45.75;
const EAVES: f32 = 47.35;

/// The walls: `[u0, v0, u1, v1]`. Behind the main part is a lower one, and behind that a shed.
const HOUSE: [f32; 4] = [-8.2, 2.7, 7.9, 14.2];
const REAR: [f32; 4] = [-4.7, 14.2, 7.9, 17.3];
const SHED: [f32; 4] = [-4.7, 17.3, 6.5, 21.6];
/// The floor of the porch between the corner posts, and of the portico in front of it.
const PORCH: [f32; 4] = [-8.2, -0.6, 7.9, 2.7];
const PORTICO: [f32; 4] = [-4.85, -2.3, 5.45, -0.6];
/// The middle of the front door, and of the walk to the street.
const DOOR: f32 = 0.3;
const WALK: [f32; 4] = [-1.8, -14.0, 0.3, -4.6];

const BUSHES: [[f32; 3]; 12] = [
    [-3.4, -3.3, 0.6],
    [-4.7, -3.3, 0.7],
    [-6.2, -2.2, 0.9],
    [-7.8, -1.8, 0.9],
    [-9.4, 0.4, 0.9],
    [-8.95, 2.2, 0.8],
    [3.9, -3.3, 0.65],
    [5.2, -3.3, 0.7],
    [6.6, -2.2, 0.9],
    [8.2, -1.8, 0.9],
    [9.2, 0.6, 0.8],
    [9.2, 3.0, 0.8],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1016.6, 273.8, -16.15));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(SHED, 42.0)]
        .map(|(plan, top)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall: WHITE,
            look: Look::Blank,
        })
        .into()
});

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in [PORCH, PORTICO] {
        m.floor(SITE.plan(deck), FLOOR, 0.12, Mat::Trim, Mat::Trim);
        m.solid(Mat::Trim, SITE.plan(deck), FOOT, FLOOR - 0.12);
    }
    // Under the front door, where the porch meets the rooms.
    m.floor(
        SITE.plan([DOOR - 0.6, HOUSE[1] - 0.15, DOOR + 0.6, HOUSE[1] + 0.12]),
        FLOOR - 0.012,
        0.1,
        Mat::Trim,
        Mat::Trim,
    );
    let foot = SITE.at(porch::STEPS, -4.7);
    steps(
        &mut m,
        foot,
        SITE.at(porch::STEPS, PORTICO[1]),
        2.9,
        [map::ground(foot), FLOOR],
        Mat::Concrete,
    );
    // Up from the street, between the low walls.
    let (foot, head) = (SITE.at(-0.75, -14.3), SITE.at(-0.75, -10.0));
    steps(
        &mut m,
        foot,
        head,
        2.35,
        [map::ground(foot), map::ground(head) + 0.03],
        Mat::Concrete,
    );
    m
});
