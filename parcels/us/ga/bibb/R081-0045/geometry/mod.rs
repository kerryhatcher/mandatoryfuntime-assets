//! 500 Martin Luther King Jr. Boulevard, once the Winchester-Moore Company: four storeys of brick over a stone front, empty.
//!
//! Its own axes have `u` to the south along the boulevard, and `v` in from there to the east. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/mlk-blvd-500.md`.

mod front;
mod sides;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{house::Site, kit::Model, parcel::*, poplar_parks::beam},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0045"],
    address: "500 Martin Luther King Jr Blvd",
    evidence: &[
        Evidence {
            what: "Outline, height, slope of the roof, the roof's hatch house, and the stair at the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: stone below with two arches and a shop front, three storeys of brick with boarded windows, cornice",
            known: Known::Seen,
            from: "Photos in the building's sale listing (2021) and in The Jaxson (2022)",
        },
        Evidence {
            what: "Sizes in the front, scaled from those photos and the measured walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Back part of the south wall: bare brick over a black and white mural; two closed arches in the back wall",
            known: Known::Seen,
            from: "Photos on the website of the Lofts at Capricorn",
        },
        Evidence {
            what: "Lines of the mural: only like it, not a copy",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The Poplar Street side, and how the back stair turns",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(408.0, 343.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan(PLAN), TOP)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        sides::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -7.4;
const TOP: f32 = 12.05;
/// How far it goes north, west, south and east.
const PLAN: [f32; 4] = [-6.65, 0.0, 6.65, 35.4];
/// The stone of the front goes up to here.
const STONE: f32 = 0.65;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(389.5, 343.25, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [n, _, south, back] = PLAN;
    // The parapets step down to the back.
    for (from, to, top) in [(0.0, 5.0, TOP), (5.0, 20.0, 11.95), (20.0, back - 0.4, 11.85)] {
        firm(&mut m, Mat::RedBrick, [n, from, n + 0.4, to], [FOOT, top]);
        firm(
            &mut m,
            Mat::RedBrick,
            [south - 0.4, from, south, to],
            [FOOT, top - if from > 1.0 { 0.45 } else { 0.0 }],
        );
    }
    firm(&mut m, Mat::RedBrick, [n + 0.4, 0.0, south - 0.4, 0.4], [FOOT, TOP]);
    firm(&mut m, Mat::RedBrick, [n, back - 0.4, south, back], [FOOT, 11.1]);
    // The hatch house on the roof, over the stairs.
    firm(&mut m, Mat::RedBrick, [n + 0.4, 21.6, -2.9, 25.0], [10.5, 13.9]);
    sides::stair(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

const LIMESTONE: Ink = C(0xb7ad9b);
const CREAM: Ink = C(0xc9c3b2);
const BOARD: Ink = C(0xb5b3a8);

/// A window closed with boards, and the stone sill under it.
fn boarded(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, BOARD, f, [u - half, u + half], [foot, top], [0.0, 0.03]);
    for i in 1..5 {
        let x = u - half + 0.4 * half * i as f32;
        slab(s, C(0x8f8d84), f, [x - 0.012, x + 0.012], [foot, top], [0.03, 0.045]);
    }
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.12, u + half + 0.12],
        [foot - 0.16, foot],
        [0.0, 0.1],
    );
}
