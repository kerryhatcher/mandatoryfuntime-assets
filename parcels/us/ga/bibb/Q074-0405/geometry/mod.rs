//! 661 Poplar Street: a store of red brick with a gable in the middle and two great round windows, over a front of rough
//! stone piers.
//!
//! Its own axes have `u` to the east along Poplar Street, from the garden to the alley, and `v` in from the street to the
//! north. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-661.md`.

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
    numbers: &["Q074-0405"],
    address: "661 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the heights of the roof, of the gable and of the walls, and the box on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front: brick, gable, windows, stone piers, glass and signs",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 16 June 2023, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The wall on the alley: its windows, those bricked up, and its lamps",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo of 623 Poplar Street, 10 July 2026, placed by the lamps in the aerial photo",
        },
        Evidence {
            what: "The far west end of the shop front, hidden by a lorry in the photo; the walls to the garden and at the back",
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
    at: Vec2::new(-70.3, 286.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 13.6)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 17.0;
const REAR: f32 = 28.0;
const FOOT: f32 = 1.6;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: 3.5,
    roof: [13.7, 12.45],
    over: 0.5,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-78.8, 299.8, 0.0));
