//! 487 Second Street: a low shop of one storey, with a black awning, between the restaurant on the corner and number 473.
//!
//! Its own axes have `u` to the north along Second Street, from number 497 on, and `v` in from the street to the west.
//! Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/second-st-487.md`.

mod front;

use std::sync::LazyLock;

use glam::Vec2;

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
    numbers: &["Q074-0408"],
    address: "487 Second St",
    evidence: &[
        Evidence {
            what: "Outline, the slope of the roof in its two parts, and the height of the front",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: cornice, sign, black awning, windows",
            known: Known::Seen,
            from: "The edge of a photo of number 497 at hey-restaurants.com, before 2026, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Where the door is, and what is under the windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back, which no photo shows. The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-10.0, 285.2),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 7.2)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 6.95;
const REAR: f32 = 26.4;
const FOOT: f32 = 0.2;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: 1.48,
    roof: [6.75, 4.6],
    over: 0.3,
    doorways: &[([2.55, 3.95], [2.75, 3.75], 0.9)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(4.1, 288.68, -90.0));
