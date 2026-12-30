//! The Law Enforcement Center, 668 Oglethorpe Street: the offices of the Sheriff with their white portal, the older jail behind them with four
//! wings round a middle, and the newer jail beside it.
//!
//! It stands askew, so places are in its own `FRAME`: `u` runs along Oglethorpe Street to the south-east, and `v` away from that street. Heights
//! are above the lab's floor, 103.0 m above sea level. Only the outside is here, as it is seen from the street: nothing of the inside, and none
//! of the security equipment. The notes are in `notes/sheriff-and-police.md` in the research cache.

mod blocks;
mod fronts;
mod grounds;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        campus::{self, Block, Look, Rows},
        kit::{Frame, Model},
        parcel::*,
    },
    *,
};
use blocks::BLOCKS;
use grounds::PARK;

pub static PARCEL: Parcel = Parcel {
    address: "Bibb County Sheriff's Office, Law Enforcement Center, 668 Oglethorpe Street",
    evidence: &[
        Evidence {
            what: "Outline and height of every building and passage",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019) and the county aerial photo of early 2025",
        },
        Evidence {
            what: "Car parks, drives, walks, lawns and the machines on roofs and ground",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Fronts at Oglethorpe and Hawthorne Street: brick, white bands and portal, tall windows in white panels, balcony, doors, flag, planters",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Number of windows of the wings, and the walls that no street shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides and the security equipment are left out on purpose",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub const FRAME: Frame = Frame {
    origin: Vec2::new(-95.0, 1245.0),
    u: Vec2::new(0.948324, -0.317305),
    v: Vec2::new(0.317305, 0.948324),
};

static MODEL: std::sync::LazyLock<Model> = std::sync::LazyLock::new(|| PARK.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(-130.0, 1265.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0x6f7173));
        fronts::draw(s);
        PARK.draw(s, &MODEL, &[]);
    },
    ground: |s, tile| PARK.ground(s, tile),
};
