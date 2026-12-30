//! 614 Poplar Street: the eastern half of a grey front with eight round-headed windows, with a showroom of windows and doors.
//!
//! Its own axes have `u` to the west along Poplar Street, from an alley with a gate to number 616, and `v` in from the
//! street to the south. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-614-616.md`.

mod front;

pub use front::{BLACK, GLASS, GREY, upper};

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
    numbers: &["Q074-0436"],
    address: "614 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, the slope of the roof, the cornice, and what stands on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: paint, windows, cornice, black shop front, its door and signs, and the gate of the alley",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 22 January 2026, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The walls on the alley and at the back",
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
    at: Vec2::new(-19.0, 367.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 12.3)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 9.5;
const REAR: f32 = 29.0;
const FOOT: f32 = 0.2;
const STOOP: f32 = 1.92;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [12.38, 11.15],
    over: 0.1,
    doorways: &[([5.93, 7.53], [6.0, 7.46], 0.95)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-14.0, 352.9, 180.0));
