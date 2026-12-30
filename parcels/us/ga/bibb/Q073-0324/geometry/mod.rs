//! 685 College Street, at the corner of Forsyth Street: long low wings with metal roofs round two courtyards, joined to a
//! Victorian house with a round bay. What the building is used for is not known.
//!
//! It stands askew, so places are in its own `FRAME`: `u` runs towards College Street, and `v` towards Forsyth Street.
//! Heights are above the lab's floor, 103.0 m above sea level. None of it can be walked into. Sources are in
//! `docs/research/college-street-685.md`.

mod blocks;
mod grounds;
mod roofs;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look, Rows},
            kit::{Frame, Model},
            outdoors::{self, round},
            parcel::*,
        },
        *,
    },
    map,
};
use blocks::BLOCKS;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0324", "Q073-0323"],
    address: "685 College Street",
    evidence: &[
        Evidence {
            what: "Outline, eaves and ridges of every roof, the round bay, and the courtyards",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Garden walls, paths, steps and parking lines",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Pale ribbed metal roofs, dark roofs of the house and the back block, and white trim at the eaves of the house",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "What the building is, and its name",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Every wall, window, door and column, and the colours of the walls",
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

pub const FRAME: Frame = Frame {
    origin: Vec2::new(-945.0, 770.0),
    u: Vec2::new(0.9703, -0.2419),
    v: Vec2::new(0.2419, 0.9703),
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-938.0, 775.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        // The house has a flat back.
        boxed(s, C(0xb9b6ad), [78.14, 20.26, 86.4, 26.26], [44.92, 45.02]);
        boxed(s, C(0xb9b6ad), [79.74, 26.26, 86.4, 32.16], [44.92, 45.02]);
        grounds::MODEL.draw(s);
        roofs::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// A point of the frame, `y` high.
fn at(u: f32, v: f32, y: f32) -> Vec3 {
    let p = FRAME.at(u, v);
    Vec3::new(p.x, y, p.y)
}

/// The way that `u` and `v` point, across the ground.
fn way(u: f32, v: f32) -> Vec3 {
    let p = FRAME.u * u + FRAME.v * v;
    Vec3::new(p.x, 0.0, p.y)
}

/// A box in the frame.
fn boxed(s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]) {
    block(
        s,
        paint,
        at((u0 + u1) / 2.0, (v0 + v1) / 2.0, (low + high) / 2.0),
        way(1.0, 0.0),
        Vec3::new(u1 - u0, high - low, v1 - v0),
    );
}
