//! 686 Poplar Street: a red brick shop of 1894 with a cream cornice, four tall windows and a deep doorway, an estate
//! agent's office.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 678 to number 690, and `v` in from the street to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-678-686.md`.

mod front;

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
    numbers: &["Q074-0441"],
    address: "686 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, the slope of the roof, and what stands on it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick, cornice, windows, shop front, doors and signs",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 25 November 2020 and 17 May 2023, with sizes scaled from the measured height and width. A tree hides the west end of the cornice",
        },
        Evidence {
            what: "That the doorway narrows inwards",
            known: Known::Seen,
            from: "The tax assessor's sketch. Its width is from the photos, which show less than the 13 feet in the sketch",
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
    at: Vec2::new(-114.0, 363.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 15.0)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 8.0;
const REAR: f32 = 19.0;
const FOOT: f32 = 3.0;
const STOOP: f32 = 5.75;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [15.1, 14.3],
    over: 0.12,
    doorways: &[(front::STREET, front::INNER, front::DEEP)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-109.8, 353.2, 180.0));
