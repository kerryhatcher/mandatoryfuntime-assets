//! 678 Poplar Street: a narrow front of brick, glass and pebbled panels from the middle of the last century, empty.
//!
//! Its own axes have `u` to the west along Poplar Street, from the car park to number 686, and `v` in from the street to
//! the south. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-678-686.md`.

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
    numbers: &["Q074-0440"],
    address: "678 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, the slope of the roof, and the low part behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick piers, panels, glass, ledges and number",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 17 May 2023 and 25 November 2020, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The walls on the car park and at the back, and what the low part behind is made of",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: the photos show only a stair behind the glass",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-106.0, 363.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 14.9), (SITE.plan(BEHIND), 8.5)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 7.8;
const REAR: f32 = 19.0;
const FOOT: f32 = 3.0;
const STOOP: f32 = 5.6;
/// The low part behind.
const BEHIND: [f32; 4] = [0.2, REAR, 6.6, 23.0];
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [15.0, 14.3],
    over: 0.12,
    doorways: &[(front::GLAZED, front::GLAZED, front::DEEP)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-102.0, 353.2, 180.0));
