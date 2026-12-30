//! The Munroe-Goolsby House, or Sylvan Lodge, 159 Rogers Avenue: a mansion of about 1841 on one floor, of stuccoed brick, with a
//! Greek fret round it under the eaves and a square lantern on its roof. It was built to face Vineville Avenue, at the right of
//! what is its front now; in 1869 the door to Rogers Avenue was made, and the porch before that took the old columns.
//!
//! `u` goes to the right along the front of today, which is to the south, and `v` inward. Heights are above the lab's floor,
//! 103.0 m above sea level. Sources are in `docs/research/munroe-goolsby-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0390"],
    address: "159 Rogers Avenue",
    evidence: &[
        Evidence {
            what: "Outlines and heights of the roof, the lantern on it, the chimneys and both porches, the ground and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m, and the county's aerial photo of 2025",
        },
        Evidence {
            what: "The front with its porch, columns, blue doors, steps, urns and the lantern's shingles and fret",
            known: Known::Seen,
            from: "A colour photo by Brian Brown on Vanishing Georgia, published 2024, and one of March 1971 in the National Register nomination",
        },
        Evidence {
            what: "The north side with its door and windows, and the back with a pilaster, two windows and the porch",
            known: Known::Seen,
            from: "Two photos of March 1971 by John J. McKay, Jr.",
        },
        Evidence {
            what: "The arched windows at the south, those of the cellar, and the recess for the old portico between two wings",
            known: Known::Seen,
            from: "A photo of about 1910 in the Washington Memorial Library, printed in a thesis of 2021. The arches in the foundation are filled today",
        },
        Evidence {
            what: "The hall across the house with its door, arch and moulded casings, and the parlor behind a wide opening with its fireplace between two windows",
            known: Known::Seen,
            from: "Two photos of March 1971 by John J. McKay, Jr., and the nomination's text",
        },
        Evidence {
            what: "What closes the old portico today, and all rooms but the halls and the parlor",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What grows at the back, but for the trees and the path",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-2666.0, 578.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: roofs::tops,

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        roofs::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// The outside of the walls.
const HOUSE: [f32; 4] = [-0.9, 1.5, 12.45, 28.6];
const FLOOR: f32 = 54.25;
const PORCH: f32 = 54.2;
const CEIL: f32 = 58.2;
/// The top of the walls, under the roof.
const WALL: f32 = 58.9;
/// The foot of the walls, inside the ground.
const FOOT: f32 = 51.6;

const STUCCO: Ink = C(0xe3e0d7);
const WHITE: Ink = C(0xecebe5);
const SHADE: Ink = C(0xc3c1b8);
const DECK: Ink = C(0x8f9fae);
const BLACK: Ink = C(0x1b1b1c);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2681.0, 577.5, 67.2));

fn at(u: f32, v: f32) -> Vec2 {
    SITE.at(u, v)
}

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

fn on_map(places: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(places.iter().map(|&[u, v]| at(u, v).to_array()).collect())
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    SITE.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

/// A Greek fret in relief along a wall, from `a` to `b`, over `y`.
fn fret(s: &mut Scene, ink: Ink, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], out: f32) {
    let tall = high - low;
    let line = tall * 0.13;
    let count = ((b - a) / (tall * 1.35)).round().max(1.0) as usize;
    let wide = (b - a) / count as f32;
    for i in 0..count {
        let (u, w) = (a + wide * i as f32, wide * 0.94);
        let y = |t: f32| low + tall * t;
        // One key: up, over, down, back in, and the foot that leads to the next.
        for ([p, q], [r, t]) in [
            ([0.0, line], [y(0.0), high]),
            ([line, w], [high - line, high]),
            ([w - line, w], [y(0.26), high - line]),
            ([w * 0.36, w - line], [y(0.26), y(0.26) + line]),
            ([w * 0.36, w * 0.36 + line], [y(0.26) + line, y(0.62)]),
            ([line, wide], [low, low + line]),
        ] {
            slab(s, ink, f, [u + p, u + q], [r, t], [-0.01, out]);
        }
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
