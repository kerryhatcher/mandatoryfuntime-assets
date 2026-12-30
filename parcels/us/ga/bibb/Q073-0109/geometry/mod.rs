//! 1238 Jefferson Terrace: a brick house of about 1911 in the Tudor manner by Neel Reid, on the narrow point of land
//! between Jefferson Terrace and Georgia Avenue. It has timbered gables, small panes, a stepped window for its stair, a
//! gabled porch, a sun room with battlements, and a brick wall that holds its yard above Georgia Avenue.
//!
//! Its own frame has `u` to the right along the front, as seen from Jefferson Terrace, and `v` in from it. Heights are above
//! the lab's floor, 103.0 m above sea level. It is a home, so it can't be walked into. Sources are in
//! `docs/research/jefferson-ter-1238.md`.

mod grounds;
mod outside;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, brickwork, sill},
            house::{Site, leaf},
            kit::{Model, wound},
            outdoors::steps,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0109"],
    address: "1238 Jefferson Terrace",
    evidence: &[
        Evidence {
            what: "The plan, the ridges, eaves and gables of the roof, the chimneys, the porch, the sun room's roof, and the wall along Georgia Avenue",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front, the sun room, the east end and the side to Georgia Avenue: brick, timbering, windows, doors, porch, drainpipes and fence",
            known: Known::Seen,
            from: "Photos by Tim Farley of 3 November 2018 (Wikimedia Commons, CC BY-SA 4.0); places and sizes scaled from the measured heights, to about 0.3 m",
        },
        Evidence {
            what: "The west end, but for its door, a window, the iron gate and the green awning, which show in part in one photo",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The part of the west end's timbering that nobody photographed is like that of the east end",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modelled, as no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1027.0, 308.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || parts().map(|(plan, high)| (plan, high)).to_vec(),

    contents: |s| {
        outside::draw(s);
        roofs::draw(s);
        grounds::draw(s);
        MODEL.draw(s);
    },
    ground: grounds::paint,
};

const BRICK: Ink = C(0x984b33);
const DARK_BRICK: Ink = C(0x74392b);
const TRIM: Ink = C(0x5f7d72);
const TRIM_SHADE: Ink = C(0x4c675e);
const STUCCO: Ink = C(0xcfcdc0);
const LEAD_LINE: Ink = C(0x9fb0a8);

const FOOT: f32 = 33.6;
/// The floor of the porch.
const FLOOR: f32 = 35.62;
/// How far the wall between chimney and stair stands out from the rest of the front.
const FORE: f32 = -0.9;
/// The left end, where that wall ends, and the right end.
const LEFT: f32 = 0.0;
const TURN: f32 = 6.6;
const RIGHT: f32 = 14.4;
/// The back of the main part, and the two wings behind it: their left sides and their backs.
const BACK: f32 = 6.95;
const WING: [f32; 2] = [5.2, 8.9];
const FAR_WING: [f32; 2] = [9.95, 11.7];
/// The sun room: `[u0, v0, u1, v1]`.
const SUN: [f32; 4] = [-4.1, -0.72, 0.0, 4.0];
/// The middle of the porch, half its width at the posts, and where its front posts stand.
const PORCH: f32 = 5.05;
const PORCH_HALF: f32 = 1.1;
const PORCH_FRONT: f32 = -2.1;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1022.0, 304.0, 166.3));

/// The outlines of its parts and how high the walls of each go.
fn parts() -> [(Vec<[f32; 2]>, f32); 4] {
    let rect = |r| wound(SITE.plan(r));
    let main = wound(SITE.outline(&[
        [LEFT, FORE],
        [TURN, FORE],
        [TURN, 0.0],
        [RIGHT, 0.0],
        [RIGHT, BACK],
        [LEFT, BACK],
    ]));
    [
        (main, 45.0),
        (rect([WING[0], BACK, FAR_WING[0], WING[1]]), 42.6),
        (rect([FAR_WING[0], BACK, RIGHT, FAR_WING[1]]), 42.4),
        (rect(SUN), 40.0),
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let deck = SITE.plan([
        PORCH - PORCH_HALF - 0.1,
        PORCH_FRONT - 0.15,
        PORCH + PORCH_HALF + 0.1,
        FORE,
    ]);
    m.floor(deck.clone(), FLOOR, 0.1, Mat::RedPaver, Mat::RedPaver);
    m.solid(Mat::RedBrick, deck, FOOT + 1.0, FLOOR - 0.1);
    let foot = SITE.at(PORCH, PORCH_FRONT - 0.75);
    steps(
        &mut m,
        foot,
        SITE.at(PORCH, PORCH_FRONT - 0.15),
        2.2,
        [map::ground(foot), FLOOR],
        Mat::RedBrick,
    );
    m
});
