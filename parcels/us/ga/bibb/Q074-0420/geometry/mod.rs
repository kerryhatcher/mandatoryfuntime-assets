//! 530 to 536 Poplar Street: two shops behind one front of white marble, and rooms over them.
//!
//! The own axes of each of the two have `u` to the west along Poplar Street, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. The dessert shop in the eastern half can be gone into;
//! the rest is closed. Sources are in `docs/research/poplar-st-530.md`.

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
    numbers: &["Q074-0420"],
    address: "530 Poplar St",
    evidence: &[
        Evidence {
            what: "Outlines, the shapes of the two roofs, the hut on one, the lower part behind, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: marble, dark bands, windows, ledges and shop fronts",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 5 December 2019, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The blue door, and the splayed way in",
            known: Known::Seen,
            from: "Photos of the dessert shop at 41nbc.com, August and November 2023",
        },
        Evidence {
            what: "The dessert shop's counters, tiles, salmon band, sunset wall, round tables, cane chairs and gold shelves",
            known: Known::Seen,
            from: "Photos at maconmelody.com, 2025, and macon-newsroom.com, 2024",
        },
        Evidence {
            what: "The size of the dessert shop, and where its counter and seats are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back walls",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(122.0, 372.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(133.0, 372.0),
    open_ground: false,

    cellars: || {
        PIZZA
            .cellars(&WEST)
            .into_iter()
            .chain([(EAST.plan(FLOORED), FLOOR)])
            .collect()
    },
    doors: || vec![front::door()],

    tops: || {
        vec![
            (EAST.plan([0.02, 0.0, SWEET.wide, SWEET.rear]), 8.0),
            (WEST.plan([0.0, 0.0, PIZZA.wide, 36.9]), 8.0),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
const FLOOR: f32 = -2.82;
/// The floor of the dessert shop, out to the pavement; and how far back the shop goes.
const FLOORED: [f32; 4] = [0.3, 0.02, 9.06, BACK];
const BACK: f32 = 12.0;

static SWEET: Row = Row {
    wide: 9.35,
    rear: 36.9,
    foot: FOOT,
    stoop: FLOOR,
    roof: [6.9, 6.4],
    over: 0.3,
    doorways: &[],
};
static PIZZA: Row = Row {
    wide: 12.05,
    rear: 34.55,
    foot: FOOT,
    stoop: -2.72,
    roof: [7.0, 5.5],
    over: 0.3,
    doorways: &[([3.18, 5.82], [3.28, 5.72], 0.9)],
};

static EAST: LazyLock<Site> = LazyLock::new(|| Site::new(138.3, 353.75, 180.0));
static WEST: LazyLock<Site> = LazyLock::new(|| Site::new(128.95, 353.75, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), false);
    m
});
