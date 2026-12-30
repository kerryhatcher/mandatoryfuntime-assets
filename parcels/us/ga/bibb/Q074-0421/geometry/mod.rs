//! 546 Poplar Street: a coffee shop under two storeys of red brick, with a green awning and a sign like a cup.
//!
//! Its own axes have `u` to the west along Poplar Street, up to an alley with a gate, and `v` in from the street to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. The coffee shop can be gone into. Sources are in
//! `docs/research/poplar-st-546.md`.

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
    numbers: &["Q074-0421", "Q074-0719"],
    address: "546 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, ridged roof, the low part and the long wing behind, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: brick, four windows, awning, splayed way in, sign with a cup, and the gate of the alley",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 13 May 2026, and photos at macon-newsroom.com, 2021, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The coffee shop: curved wall of boards, hanging wooden ceiling, long bench, stone wall, menus, glass case, posts of whole trunks",
            known: Known::Seen,
            from: "Photo essay at macon-newsroom.com, 2021",
        },
        Evidence {
            what: "The size of the coffee shop, and how far in its parts are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows on the alley and at the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(111.0, 404.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(111.0, 372.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(FLOORED), FLOOR)],
    doors: || vec![front::door()],

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 8.2),
            (SITE.plan([0.0, ROW.rear, ROW.wide, WING[1]]), 4.6),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
const FLOOR: f32 = -2.36;
/// The floor of the coffee shop, out to the pavement; and how far back the shop goes.
const FLOORED: [f32; 4] = [0.3, 0.02, 10.42, BACK];
const BACK: f32 = 17.5;
/// The long wing behind: from and to.
const WING: [f32; 2] = [40.9, 63.9];

static ROW: Row = Row {
    wide: 10.75,
    rear: 36.7,
    foot: FOOT,
    stoop: FLOOR,
    roof: [7.1, 6.95],
    over: 0.35,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(116.85, 353.75, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), false);
    m
});
