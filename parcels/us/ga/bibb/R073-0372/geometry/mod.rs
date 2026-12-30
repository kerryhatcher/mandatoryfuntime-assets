//! 512 Poplar Street: the open side of Kudzu Seafood, with a porch on the street and a bar on its roof.
//!
//! Its own axes have `u` to the west along Poplar Street from the Napier Building, and `v` in from the street to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. One can go in at the porch and up to the roof.
//! Sources are in `docs/research/poplar-st-512.md`.

mod below;
mod deck;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::city::{
    world::{
        facade::*,
        furniture::{self, turned},
        house::Site,
        kit::Model,
        outdoors::{self},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0372"],
    address: "512 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the roof deck, its gable, canopy and flat roofs, the lower deck behind, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The porch: brick piers, wooden posts and truss, rails, cornice, and the glass front behind",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 10 December 2020 and 22 January 2026",
        },
        Evidence {
            what: "The roof bar: L-shaped counter, canopy, stools, tables, armchairs, strings of lamps, and the hall under the gable",
            known: Known::Seen,
            from: "Photos of The Wheelhouse at visitmacon.org",
        },
        Evidence {
            what: "The room on the ground floor, the stair, and the room at its head",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back, a storey of brick under the lower deck",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(157.0, 370.0),
    open_ground: false,

    cellars: || vec![(SITE.plan([0.28, 0.3, WIDE - 0.28, REAR]), FLOOR)],
    doors: below::doors,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, WIDE, HALL]), 8.0),
            (SITE.plan([0.0, HALL, WIDE, REAR]), 8.4),
            (SITE.plan([0.0, REAR, WIDE, END]), 2.6),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        below::draw(s);
        deck::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
const FLOOR: f32 = -3.3;
/// The height of the roof deck.
const DECK: f32 = 3.38;
const WIDE: f32 = 7.7;
/// Where the porch ends, the hall on the roof begins and ends, and the tall part and the whole end.
const PORCH: f32 = 6.1;
const HALL: f32 = 9.9;
const BACK: f32 = 19.4;
const REAR: f32 = 25.2;
const END: f32 = 32.0;
/// The stair along the east wall: how wide it is, and where its two flights start and end.
const STAIR: [f32; 2] = [0.34, 1.56];

const UPPER: [f32; 2] = [18.9, 24.0];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(161.6, 353.75, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    below::build(&mut m);
    deck::build(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

/// The same, but only seen.
fn show(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.show(mat, SITE.plan(plan), low, high);
}

/// A direction on the map from one in the building's own axes.
fn turn(d: Vec2) -> Vec2 {
    SITE.0.u * d.x + SITE.0.v * d.y
}

/// An iron rail of level bars, along `u`, with posts.
fn rail(m: &mut Model, [a, b]: [f32; 2], v: f32, y: f32) {
    for i in 0..6 {
        let at = y + 0.16 + 0.17 * i as f32;
        firm(m, Mat::Charcoal, [a, v - 0.02, b, v + 0.02], [at, at + 0.04]);
    }
    let count = ((b - a) / 1.4).ceil() as usize;
    for i in 0..=count {
        let u = a + 0.03 + (b - a - 0.06) * i as f32 / count as f32;
        firm(
            m,
            Mat::Charcoal,
            [u - 0.03, v - 0.03, u + 0.03, v + 0.03],
            [y, y + 1.09],
        );
    }
}
