//! Piedmont Macon North Hospital, 400 Charter Boulevard, which was Coliseum Northside Hospital: the hospital and its two
//! medical office buildings, in tan brick with long dark windows under ledges of pale stone.
//!
//! It stands askew, so places are in its own `FRAME`: `u` comes out of the front, and `v` runs along it from the office
//! buildings to the hospital. Heights are above the lab's floor, 103.0 m above sea level. None of it can be walked
//! into. Sources are in `docs/research/piedmont-macon-north.md`.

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
            outdoors::{self},
            parcel::*,
        },
        *,
    },
    map,
};
use blocks::BLOCKS;

pub static PARCEL: Parcel = Parcel {
    address: "400 Charter Boulevard",
    evidence: &[
        Evidence {
            what: "Outline and height of every part, and of the two car shelters behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "The emergency porch with its signs and island, the porch of the Outpatient Center, and the blue awnings",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Which building is which, and where the main and emergency entrances are",
            known: Known::Seen,
            from: "Campus map on piedmont.org",
        },
        Evidence {
            what: "Front: tan brick, long dark windows under pale ledges, piers, the tall tower with its glass slot, the entrance canopy with its blue band, the signs and flag",
            known: Known::Seen,
            from: "Photos on piedmont.org and Wikimedia Commons",
        },
        Evidence {
            what: "Lawn in the drive before the entrance",
            known: Known::Seen,
            from: "County aerial photo of 2025, and the same photos",
        },
        Evidence {
            what: "Back and south sides: where windows and doors are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Posts of the canopy and the car shelters",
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
    also: &[
        Vec2::new(-7184.2, 475.6),
        Vec2::new(-7203.1, 466.0),
        Vec2::new(-7217.5, 462.2),
    ],
    ..Parcel::EMPTY
};

pub const FRAME: Frame = Frame {
    origin: Vec2::new(-7210.0, 540.0),
    u: Vec2::new(0.82597, 0.56371),
    v: Vec2::new(-0.56371, 0.82597),
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-7170.0, 480.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0x9a978f));
        fronts::draw(s);
        entrances::draw(s);
    },
    ground: |s, tile| entrances::PARK.ground(s, tile),
};
