//! The Circle K at 1194 Forsyth Street, on the corner of College Street: a canopy over two pumps, and a low store with a
//! hipped roof of shingles.
//!
//! It stands askew, so places are in its own `FRAME`: `u` runs along the front of the store to the east, and `v` goes from
//! Forsyth Street back to it. Heights are above the lab's floor, 103.0 m above sea level. None of it can be walked into.
//! Sources are in `docs/research/forsyth-street-gas-station.md`.

mod forecourt;
mod store;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{kit::Frame, outdoors::round, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0519"],
    address: "1194 Forsyth Street",
    evidence: &[
        Evidence {
            what: "Outline and height of the canopy, and eaves, ridge and hips of the store's roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Concrete by the pumps, tank covers, parking lines, dumpster pen, cooler box, dish and roof vent",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "It is a Circle K",
            known: Known::Seen,
            from: "Listings at usbranches.bmo.com and GasBuddy",
        },
        Evidence {
            what: "Pale ribbed deck and red edge of the canopy, and dark shingles",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Pumps and columns under the canopy",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls, windows and doors of the store, and its colours",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Signs, and where the price sign stands",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-789.3, 804.4)],
    ..Parcel::EMPTY
};

pub const FRAME: Frame = Frame {
    origin: Vec2::new(-782.0, 824.0),
    u: Vec2::new(0.9533, -0.3020),
    v: Vec2::new(0.3020, 0.9533),
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-780.0, 826.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (FRAME.rect(store::ROOF), store::RIDGE_HIGH),
            (FRAME.rect(forecourt::CANOPY), forecourt::CANOPY_HIGH[1]),
        ]
    },

    contents: |s| {
        store::draw(s);
        forecourt::draw(s);
    },
    ground: forecourt::paint,
};

/// A point of the frame, `y` high.
fn at(u: f32, y: f32, v: f32) -> Vec3 {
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
        at((u0 + u1) / 2.0, (low + high) / 2.0, (v0 + v1) / 2.0),
        way(1.0, 0.0),
        Vec3::new(u1 - u0, high - low, v1 - v0),
    );
}
