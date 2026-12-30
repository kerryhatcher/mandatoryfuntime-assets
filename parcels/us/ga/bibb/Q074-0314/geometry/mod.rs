//! Holsey Temple CME Church, 1011 Washington Avenue: red brick with two unlike towers and a gable like stairs between
//! them. The vestibule, the rooms in the towers and the sanctuary with its organ can be walked into.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1011.md`.

mod furniture;
mod grounds;
mod inside;
mod outside;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Site, leaf},
            kit::Model,
            outdoors::{self},
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0314"],
    address: "1011 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the church, its roof with the brick edges beside it, both towers, the middle of the front, and the two low parts at the back",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: three doors under pointed lights, windows, names, bands of brick, battlements, the louvres and the spire with its cross, the mended crack, hedges, urns, wooden cross and board",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Sides: brick piers with pointed windows of coloured glass between them under white keystones, a red pipe, and the covered way of white metal",
            known: Known::Seen,
            from: "Google Street View, June 2023, from 1003 and 1027 Washington Avenue",
        },
        Evidence {
            what: "Paved yard behind, paving at the door, and two machines on the ground",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Organ with bare pipes in a recess under a wide arch with bulbs, panelled wood beside it, plaster walls, a ribbed glass lamp, and a table with turned legs",
            known: Known::Seen,
            from: "Old photo without a date, maconga.org",
        },
        Evidence {
            what: "All other things inside: vestibule, rooms in the towers, ceiling, platform, pulpit, and the shape and number of the pews",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Number of windows in the sides, the western side of the western tower, the back, and the openings of the level below, which is left out inside",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-681.5, 388.0),
    open_ground: false,

    cellars: Vec::new,
    doors: inside::doors,

    tops: || {
        vec![
            (SITE.plan([U0, V0, U1, V1]), RIDGE),
            (SITE.plan(WEST), PIERS),
            (SITE.plan(EAST), 54.7),
            (SITE.plan(APSE), 36.0),
            (SITE.plan(ANNEX), 30.6),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: grounds::lay,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-676.0, 396.0, -29.25));

const BRICK: Ink = M(Mat::RedBrick);
/// Raised brick, a little lighter as it catches the light.
const RAISED: Ink = C(0x9c5038);
const STONE: Ink = C(0xcfc6b4);
const WHITE: Ink = C(0xe4e2da);
const SHINGLE: Ink = C(0x6b4a3c);
const BROWN: Ink = C(0x5a3626);

/// The outer faces of the church, and of its walls inside.
const U0: f32 = -9.1;
const U1: f32 = 7.45;
const V0: f32 = -3.9;
const V1: f32 = 18.4;
const THICK: f32 = 0.5;
/// The front doors, the ridge and the organ are on this line.
const MIDDLE: f32 = -0.8;
const WEST: [f32; 4] = [-9.35, -5.8, -3.5, 0.1];
const EAST: [f32; 4] = [1.95, -5.1, 7.3, 0.1];
/// The upper part of the eastern tower stands back from the lower.
const BELFRY: [f32; 4] = [2.2, -4.75, 6.8, -0.15];
const APSE: [f32; 4] = [-4.0, V1, 2.4, 20.6];
const ANNEX: [f32; 4] = [2.4, V1, 7.1, 21.6];
/// Below the lowest ground, which falls 4 m to the back.
const FOOT: f32 = 24.0;
const FLOOR: f32 = 29.6;

/// The top of the brick along the sides, and the edge of the roof behind it.
const SIDES: f32 = 36.0;
const EAVES: f32 = 34.95;
const RIDGE: f32 = 41.85;
/// The rim of the western tower between its battlements, and the top of its corners.
const RIM: f32 = 41.2;
const PIERS: f32 = 42.6;
/// Where the eastern tower gets narrower, and its white cornice.
const SHOULDER: f32 = 37.7;
const CORNICE: f32 = 43.5;
/// Half the opening of the front doors, and their height.
const DOORWAY: [f32; 2] = [0.8, 2.25];
/// The face of the wall between the vestibule and the sanctuary, on the side of the sanctuary.
const NAVE: f32 = WEST[3];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    grounds::build(&mut m);
    m
});
