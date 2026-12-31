//! 620 to 640 Poplar Street: three empty shops of one storey, two under one cream front and one behind dark green metal, with
//! a mural on the wall to the car park.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 616 to the car park, and `v` in from the street to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-620-640.md`.

mod front;
mod mural;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{
        facade::*,
        house::Site,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0438"],
    address: "620-640 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the heights of the three roofs and of the walls between them, and what stands on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The three fronts, the mural, and the wall to the car park with its windows and door",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 5 September 2024, with sizes scaled from the measured heights and widths",
        },
        Evidence {
            what: "How wide the mural is, and the figures in it, which are simplified",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-46.0, 367.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 9.1)],

    contents: |s| {
        front::draw(s);
        s.artwork(mural::draw);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 27.2;
const REAR: f32 = 29.2;
const FOOT: f32 = 1.0;
const STOOP: f32 = 3.22;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [8.5, 7.9],
    over: 0.6,
    doorways: &[([22.35, 23.9], [22.35, 23.9], 1.1)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-32.82, 352.45, 180.0));
