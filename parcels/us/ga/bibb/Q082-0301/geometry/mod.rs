//! 445 Hazel Street: the Roxy as it was in the 1950s, a cinema for the Black people of the town while they were kept out of
//! the others: a half-round hall of ribbed steel behind a white front, with a marquee over the pavement and the name on an
//! upright sign. It stands empty and rusted today; the owner chose to show its best years (#283).
//!
//! Sources are in `notes/roxy-theatre.md` in the research cache.

mod hall;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, kit::Model, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0301"],
    address: "445 Hazel St",
    evidence: &[
        Evidence {
            what: "Hall: a half circle of 6.2 m, its length, place and ridge, the fall of the ground, and the wing behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards in the arch, upright sign with the name, marquee with two faces, round ventilators, low block with a pier",
            known: Known::Seen,
            from: "The photo of the 1950s that a family lent to Macon Newsroom",
        },
        Evidence {
            what: "Two doors with a window between them, four windows in the arch",
            known: Known::Seen,
            from: "Photo of the Historic Macon Foundation, 2021, and the old photo",
        },
        Evidence {
            what: "Red leather seats in rows far apart, a very small balcony with an office beside it, a box office, a stage with doors behind it",
            known: Known::Seen,
            from: "The Macon Telegraph of 1949 as the Historic Macon Foundation quotes it, and Macon Newsroom, 2015",
        },
        Evidence {
            what: "The first film and the day it opened",
            known: Known::Seen,
            from: "Cinema Treasures",
        },
        Evidence {
            what: "All colours, the words on the marquee and the posters",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plan of the inside, its walls, stair, restrooms, counter, screen and lamps, and the number of seats",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Back wall, and the steps at the stage door",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static MODEL: LazyLock<Model> = LazyLock::new(hall::build);
/// The wing behind and the yard.
static WING: LazyLock<Model> = LazyLock::new(|| HOME.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(306.1, 1388.7),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: hall::doors,

    tops: || hall::tops().into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        hall::draw(s);
        HOME.draw(s, &WING);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

pub static HOME: Home = Home {
    at: [298.35, 1410.42, 0.4],
    floor: 1.86,
    coat: Coat {
        wall: C(0xe9e9e4),
        boards: Some(0.16),
        base: C(0xc4625a),
        trim: C(0xf3f3ef),
        shutter: C(0x2a302e),
        roof: C(0x8a4a38),
        door: C(0xdcdcd6),
    },
    parts: &[Part::new(
        [13.6, 35.9, 17.2, 40.7],
        4.3,
        0.05,
        Crown::Shed(On::Left(0.0), 5.0),
    )],
    walls: &[
        (On::Front(35.9), &[sash(&[15.4], 0.46, [0.65, 2.75])]),
        (On::Right(17.2), &[sash(&[37.1, 39.5], 0.46, [0.65, 2.75])]),
    ],
    yard: Yard {
        lot: &[[312.5, 1367.7], [299.7, 1367.5], [299.6, 1409.1], [313.3, 1409.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
