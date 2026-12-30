//! 552 Poplar Street, the eastern part of the Dannenberg West lofts, and the long shed behind it.
//!
//! Its own axes have `u` to the west along Poplar Street, up to number 566, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. It is closed: no picture shows its inside. Sources are in
//! `docs/research/poplar-st-552.md`.

mod front;
mod rest;

pub mod west;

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
    numbers: &["Q074-0422", "Q074-0688"],
    address: "552 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, ridged roof, height of the front, and the shed behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: brown brick, arched windows, stone brackets, copper edge, awning, doors, hanging sign",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 13 May 2026 and 31 January 2023, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The shed: painted blocks, and the stump of a brick wall at its side",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 13 May 2026",
        },
        Evidence {
            what: "Windows at the back and on the alley, and the doors of the shed",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(88.0, 407.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(96.4, 370.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 8.4), (SITE.plan(SHED), 3.4)],

    contents: |s| {
        front::draw(s);
        rest::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
/// The shed behind this building and the next.
const SHED: [f32; 4] = [-0.3, 43.7, 29.5, 63.5];

static ROW: Row = Row {
    wide: 13.05,
    rear: 34.1,
    foot: FOOT,
    stoop: -2.1,
    roof: [7.35, 7.3],
    over: 0.35,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(102.9, 353.5, 180.0));
