//! The park at Willingham Court, with its playground and the worn court by the ditch.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Willingham Court park, 542 Willingham Court",
    evidence: &[
        Evidence {
            what: "Courts, walks, play grounds, fences and what stands in them: places and sizes",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "The ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Colours, and what kind of thing each is",
            known: Known::Seen,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Heights, and the make of the play sets, tables, benches and fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub static PARK: Park = Park {
    name: "Willingham Court",
    areas: &[
        Area(
            Mat::Mulch,
            3,
            &[
                [519.6, -1481.2],
                [521.4, -1481.6],
                [521.1, -1483.4],
                [528.4, -1484.3],
                [528.7, -1482.5],
                [530.6, -1482.7],
                [532.2, -1470.2],
                [534.4, -1468.2],
                [521.4, -1466.8],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[[517.0, -1507.6], [528.4, -1509.2], [529.6, -1488.6], [520.2, -1487.4]],
        ),
        Area(
            Mat::Concrete,
            4,
            &[[520.8, -1502.8], [523.2, -1503.6], [525.2, -1496.2], [523.2, -1495.4]],
        ),
        Area(
            Mat::Concrete,
            4,
            &[[520.6, -1494.4], [527.6, -1494.0], [527.8, -1489.0], [521.4, -1488.0]],
        ),
        Area(
            Mat::Dirt,
            2,
            &[
                [533.0, -1512.0],
                [536.4, -1512.0],
                [535.4, -1500.0],
                [537.4, -1490.0],
                [540.4, -1473.4],
                [538.4, -1472.4],
                [534.4, -1487.6],
                [532.4, -1498.0],
            ],
        ),
    ],
    lows: &[Low(
        0.2,
        0.2,
        Mat::Bark,
        &[
            [533.0, -1470.2],
            [530.6, -1482.6],
            [528.7, -1482.4],
            [528.4, -1484.2],
            [521.1, -1483.4],
            [521.3, -1481.6],
            [519.6, -1481.3],
            [521.4, -1466.8],
            [534.4, -1468.1],
        ],
    )],
    set: &[
        Fix(Set::Swings(2, C(0x5a4a40)), [526.2, -1479.2, 5.0]),
        Fix(Set::Tower(C(0x7a5a3c), C(0xe0cf96), C(0x9a7a50)), [526.8, -1470.2, 0.0]),
        Fix(Set::Hoop, [522.4, -1508.8, 84.0]),
        Fix(Set::Hoop, [524.4, -1487.1, 264.0]),
    ],
    walk: ([524.0, -1475.0], [525.0, -1487.0], 26.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(525.5, -1476.0), true);
