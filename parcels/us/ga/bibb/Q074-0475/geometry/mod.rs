//! Macon Rocks, 527 D.T. Walton Way: a climbing gym in two old brick buildings side by side. The southern one, of three
//! storeys under stucco, has the entrance, a bouldering room and the fitness room. The northern one lost its roof and
//! its floors, and is now one tall hall of climbing walls under a new steel roof.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/macon-rocks.md`.

mod crag;
mod outside;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        facade::{Gap, brickwork, side},
        kit::{Model, wound},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0475"],
    address: "527 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plans of the two buildings and the brick block behind them, and the heights of their old walls",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front, the north side, the new upper storey and roof of the hall, the windows, entrance and sign",
            known: Known::Seen,
            from: "Photos of 2020 to 2023 at macon-newsroom.com, visitmacon.org and newtownmacon.com; sizes scaled from the measured heights, to about 0.4 m",
        },
        Evidence {
            what: "Inside: the tall roped walls, the deck and stairs of steel, the bouldering walls on two levels, the platform and lift, the plank walls and ceiling, and the fitness room with its windows to the hall",
            known: Known::Seen,
            from: "Photos of 2021 to 2024 at cwapro.org, visitmacon.org and the gym's own site; places judged by the windows and walls they show, to about 1 m",
        },
        Evidence {
            what: "Where exactly the stairs and doorways are, the desk and what else is in the entrance, the party room, and which holds are where",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The brick block behind is closed: nothing was found of what is in it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-272.0, 392.0),
    open_ground: false,

    cellars: || vec![(pit(), PIT), (stage(), FLOOR), (house(0.2), FLOOR)],
    doors: || vec![outside::door()],

    tops: || {
        vec![
            (hall(), 24.05),
            (house(0.0), 25.8),
            (BLOCK.map(|p| p.to_array()).to_vec(), 24.9),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
    },
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Concrete, &walk(0.0, WALK - 0.4), 1);
        s.lay(tile, Mat::RedPaver, &walk(WALK - 0.4, WALK), 1);
        s.lay(
            tile,
            Mat::Lawn,
            &[[-281.0, 382.6], [-281.0, 386.3], [-273.5, 386.2], [-275.0, 383.4]],
            1,
        );
    },
};

/// The front from the north corner, past where the two buildings meet, to where the office next door starts.
const NORTH: Vec2 = Vec2::new(-254.7, 385.9);
const MEET: Vec2 = Vec2::new(-261.555, 396.4);
const SOUTH: Vec2 = Vec2::new(-266.45, 403.9);
/// The other corners: of the hall at the back, and of the house at the back.
const NORTH_WEST: Vec2 = Vec2::new(-281.3, 386.4);
const SOUTH_WEST: Vec2 = Vec2::new(-282.7, 404.9);
/// The wall between the two buildings, from its face in the hall to its face in the house.
const PARTY: [f32; 2] = [396.35, 396.8];
/// The brick block behind them.
const BLOCK: [Vec2; 6] = [
    Vec2::new(-289.4, 384.3),
    Vec2::new(-289.4, 404.5),
    Vec2::new(-282.7, 404.6),
    Vec2::new(-282.7, 396.9),
    Vec2::new(-281.3, 396.9),
    Vec2::new(-281.3, 384.4),
];
/// How thick the walls are, and how wide the pavement is.
const WALL: f32 = 0.45;
const WALK: f32 = 3.8;
/// How far the new front of the hall's upper part stands behind the old one.
const BACK: f32 = 1.35;

const FOOT: f32 = 11.8;
/// The floors: under the roped walls, of the entrance and the stage in the hall, and of the two storeys above.
const PIT: f32 = 12.85;
const FLOOR: f32 = 13.5;

const THIRD: f32 = 21.4;
/// The edge of the stage and of the deck over it.
const EDGE: f32 = 391.5;

/// A line on the map, moved by `by` to the side that it faces.
fn moved([a, b]: [Vec2; 2], by: f32) -> [Vec2; 2] {
    let d = (b - a).normalize();
    let out = Vec2::new(-d.y, d.x) * by;
    [a + out, b + out]
}

/// The place on the front `inward` metres behind it, at a given `z`.
fn front(z: f32, inward: f32) -> Vec2 {
    let [a, b] = moved([SOUTH, NORTH], -inward);
    a.lerp(b, (z - a.y) / (b.y - a.y))
}

fn hall() -> Vec<[f32; 2]> {
    [NORTH_WEST, Vec2::new(-281.3, PARTY[1]), MEET, NORTH]
        .map(|p| p.to_array())
        .to_vec()
}

/// The rooms of the house, or with `inset` 0 the whole of it.
fn house(inset: f32) -> Vec<[f32; 2]> {
    let north = if inset > 0.0 { PARTY[0] } else { PARTY[1] };
    [
        Vec2::new(-282.7 + inset, north),
        SOUTH_WEST + Vec2::new(inset, -inset),
        front(SOUTH.y - inset, inset),
        front(north, inset),
    ]
    .map(|p| p.to_array())
    .to_vec()
}

fn pit() -> Vec<[f32; 2]> {
    [
        Vec2::new(-281.2, 386.6),
        Vec2::new(-281.2, EDGE),
        front(EDGE, 0.2),
        front(386.2, 0.2),
    ]
    .map(|p| p.to_array())
    .to_vec()
}

fn stage() -> Vec<[f32; 2]> {
    [
        Vec2::new(-281.2, EDGE),
        Vec2::new(-281.2, PARTY[0]),
        front(PARTY[0], 0.2),
        front(EDGE, 0.2),
    ]
    .map(|p| p.to_array())
    .to_vec()
}

/// A strip of the pavement along the front.
fn walk(near: f32, far: f32) -> Vec<[f32; 2]> {
    let ([a, b], [d, c]) = (moved([SOUTH, NORTH], near), moved([SOUTH, NORTH], far));
    [a, b, c, d].map(|p| p.to_array()).to_vec()
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});
