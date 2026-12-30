//! 400 Poplar Street: three brick shops of three storeys, now one clinic.
//!
//! Its own axes have `u` to the west along Poplar Street from the corner of the boulevard, and `v` in from the street
//! to the south. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/poplar-st-400.md`.

mod front;
mod sides;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0027"],
    address: "400 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the lines between its three parts, heights and slopes of the roofs, and what stands on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: arched sashes, three different cornices, shop fronts, doors and the clinic's sign",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 26 March 2025, with sizes scaled from the measured walls to about 0.3 m",
        },
        Evidence {
            what: "Back porch and brick yard: where they are",
            known: Known::Seen,
            from: "County aerial photo of 2025 and the assessor's sketch",
        },
        Evidence {
            what: "Windows and doors on the boulevard and at the back, and how the porch is built",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(338.0, 365.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, A, DEEP]), 8.9),
            (SITE.plan([A, 0.0, C_END, SHORT]), 8.7),
        ]
    },

    contents: |s| {
        front::draw(s);
        sides::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::RedPaver, &SITE.plan([A, SHORT, 28.6, 32.3]), 2);
        s.lay(tile, Mat::Mulch, &SITE.plan([4.5, DEEP, A - 1.0, 32.3]), 2);
    },
};

const FOOT: f32 = -6.0;
/// Where the corner part, the middle part and the west part end, and how deep the first and the others are.
const A: f32 = 16.95;
const B: f32 = 25.5;
const C_END: f32 = 32.4;
const DEEP: f32 = 29.9;
const SHORT: f32 = 25.1;

const BRICK: Ink = C(0x74443b);
const DARK_BRICK: Ink = C(0x5b352e);
const CREAM: Ink = C(0xcbc3b0);
const TEAL: Ink = C(0x49727c);
const BLACK: Ink = C(0x262c33);
const GLASS: Ink = C(0x2b333d);
const CURTAIN: Ink = C(0x93a5b5);

/// The sashes of the upper floors: how each window is made in this building.
const SASH: Sash = Sash {
    frame: CREAM,
    glass: GLASS,
    panes: [3, 2],
    blind: None,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(355.1, 352.1, 180.0));

/// A wall of windows with a dark brick arch and a sill round each.
fn windowed(s: &mut Scene, f: Face, u: [f32; 2], y: [f32; 2], windows: &[Gap], others: &[Gap]) {
    let all: Vec<_> = windows.iter().chain(others).copied().collect();
    brickwork(s, BRICK, f, u, y, 0.3, &all);
    for (i, w) in windows.iter().enumerate() {
        let blind =
            [Some((CURTAIN, 1.0)), Some((CURTAIN, 0.62)), Some((CURTAIN, 1.0)), None][(i * 3 + windows.len()) % 4];
        glazed(s, f, w, 0.14, Sash { blind, ..SASH });
        sill(s, DARK_BRICK, f, w);
    }
    for w in all.iter().filter(|w| w.rise > 0.0) {
        hood(s, DARK_BRICK, f, w, 0.24, 0.0, 0.025);
    }
}
