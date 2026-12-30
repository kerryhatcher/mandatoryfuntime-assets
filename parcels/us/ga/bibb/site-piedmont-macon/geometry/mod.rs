//! Piedmont Macon Medical Center, 350 Hospital Drive, which was Coliseum Medical Centers: the main hospital of cream
//! brick, the buildings A to F round it, and the bridges between them.
//!
//! The hospital stands askew, so places are in its own `FRAME`: `u` runs along the front to the viewer's right, and `v`
//! comes out of it. Heights are above the lab's floor, 103.0 m above sea level. None of it can be walked into. Sources
//! are in `docs/research/piedmont-macon.md`.

mod blocks;
mod entrances;
mod fronts;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look, Rows},
            kit::Frame,
            parcel::*,
        },
        *,
    },
    map,
};
use blocks::BLOCKS;

pub static PARCEL: Parcel = Parcel {
    address: "350 Hospital Drive",
    evidence: &[
        Evidence {
            what: "Outline and height of every building and bridge, and of the boxes on the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Which building is which",
            known: Known::Seen,
            from: "Campus map and hospital map on piedmont.org",
        },
        Evidence {
            what: "Front of the main hospital: cream brick piers, rows of wide windows, the middle bay, the open ground floor of the two front wings, and the name on the roof",
            known: Known::Seen,
            from: "Photo on piedmont.org, square on",
        },
        Evidence {
            what: "The walk-in and the ambulance entrance, their signs, drives and islands",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026, and the county aerial photo of 2025",
        },
        Evidence {
            what: "Helipad with its cross, east of building A",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Walls and windows of buildings A to F, and the back and sides of the main hospital",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Undersides of the bridges, and posts of the canopies",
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
    also: &blocks::ALSO,
    ..Parcel::EMPTY
};

pub const FRAME: Frame = Frame {
    origin: Vec2::new(115.0, -1355.0),
    u: Vec2::new(0.88498, -0.46559),
    v: Vec2::new(0.46559, 0.88498),
};

static DETAIL: Detail = Detail {
    at: Vec2::new(110.0, -1385.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xb9b5aa));
        fronts::draw(s);
        entrances::draw(s);
    },
    ground: |s, tile| {
        fronts::paint(s, tile);
        entrances::PARK.ground(s, tile);
    },
};
