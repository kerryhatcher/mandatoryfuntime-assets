//! 566 Poplar Street, Dannenberg West: twelve lofts behind two old shop fronts of brown Roman brick.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 552 up to Grant's Lounge, and `v` in from the
//! street to the south. Heights are above the lab's floor, 103.0 m above sea level. The lobby, the corridors of both
//! floors, the lounge and one flat can be gone into. Sources are in `docs/research/poplar-st-566.md`.

mod flat;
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
    numbers: &["Q074-0677"],
    address: "566 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the two ridged roofs, the box behind, and the height of the front",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: brown brick, arched windows, prism glass, awnings, copper edge, door with a tall 566",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 31 January 2023, and the listing at RentCafe, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Corridors with a brick wall, the lounge with its sofa, brown doors, and a flat behind the shop window",
            known: Known::Seen,
            from: "Photos in the listing at RentCafe",
        },
        Evidence {
            what: "Where the corridors, the stair, the lounge and the doors are, and the sizes of the rooms",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The bedroom of the flat, and what stands in it",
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
    at: Vec2::new(81.5, 370.0),
    open_ground: false,

    cellars: || {
        vec![
            (SITE.plan([IN[0], 0.02, IN[1], SOUTH]), FLOOR),
            (SITE.plan([WELL[0], SOUTH - 0.02, WELL[1], WELL[2]]), FLOOR),
        ]
    },
    doors: || vec![front::door(), flat::door()],

    tops: || vec![(SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 9.1)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
/// The two floors, and the ceilings over them.
const FLOOR: f32 = -1.72;

/// The inner faces of the outer walls, and the line of the brick wall between the two old shops.
const IN: [f32; 2] = [0.36, 16.29];
const SPINE: f32 = 8.45;

const NORTH: f32 = 16.2;
const SOUTH: f32 = 18.1;
/// The stair: its sides, and how far back it goes.
const WELL: [f32; 3] = [3.6, 6.2, 24.9];

static ROW: Row = Row {
    wide: 16.65,
    rear: 34.1,
    foot: FOOT,
    stoop: FLOOR,
    roof: [8.05, 8.0],
    over: 0.35,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(89.85, 353.5, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), false);

    m
});
