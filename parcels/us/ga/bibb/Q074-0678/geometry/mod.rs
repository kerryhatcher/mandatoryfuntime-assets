//! 576 Poplar Street: Grant's Lounge, a music club since 1971, under two storeys of tall windows.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 566 up to number 582, and `v` in from the street
//! to the south. Heights are above the lab's floor, 103.0 m above sea level. The club can be gone into. Sources are in
//! `docs/research/poplar-st-576.md`.

mod front;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        facade::*,
        house::Site,
        kit::Model,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0678"],
    address: "576 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the roof that falls to the back, and the height of the front",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: buff brick, four arches with round lights, brackets, green ground floor with iron columns, posters",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 9 June 2025, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The club: wall of fame, bars with red tops, records, booths, chandeliers, stage with its banner and lights",
            known: Known::Seen,
            from: "Photos by Macon Magazine, The Macon Newsroom, Visit Macon and Hole in the Donut",
        },
        Evidence {
            what: "Where each of these is in the club, and its size and ceiling",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows at the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(65.0, 368.0),
    open_ground: false,

    cellars: || {
        [PORCH, [0.32, 1.8, 15.88, END], [PORCH[2] + 0.1, 0.3, 15.88, 1.82]]
            .map(|plan| (SITE.plan(plan), FLOOR))
            .to_vec()
    },
    doors: || vec![front::door()],

    tops: || vec![(SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 14.0)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
const FLOOR: f32 = -0.9;

/// The open porch with the two columns, and where the club ends.
const PORCH: [f32; 4] = [6.6, 0.02, 10.0, 1.8];
const END: f32 = 22.7;

static ROW: Row = Row {
    wide: 16.2,
    rear: 23.0,
    foot: FOOT,
    stoop: FLOOR,
    roof: [13.75, 11.75],
    over: 1.0,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(73.2, 353.5, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), false);
    m
});
