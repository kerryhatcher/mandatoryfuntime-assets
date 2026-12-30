//! 194 Spring Street: a building of 1929 with a steep dark roof along Spring Street and the flat-roofed block of the next lot behind it.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0101"],
    address: "194 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Dark roof and white flat roof, the paved court in front",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-483.8, -234.6));

pub static HOME: Home = Home {
    at: [-487.85, -244.71, 90.1],
    floor: 2.93,
    coat: Coat {
        wall: C(0xa8553f),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xe9e5da),
        shutter: C(0x2a302e),
        roof: C(0x4c4f53),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 1.0, 20.29, 7.4], 3.1, 0.35, Crown::Wide(5.9))],
    walls: &[
        (
            On::Front(1.0),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[1.45, 4.35, 7.25, 10.14, 13.04, 15.94, 18.84], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[2.6, 5.8], 0.46, [0.65, 2.55]), sash(&[4.2], 0.36, [3.45, 4.55])],
        ),
        (
            On::Right(20.29),
            &[sash(&[2.6, 5.8], 0.46, [0.65, 2.55]), sash(&[4.2], 0.36, [3.45, 4.55])],
        ),
    ],
    porches: &[Porch {
        deck: [7.6, -0.1, 9.2, 1.0],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([8.4, -0.1], On::Front(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[0.4, -12.0], [20.0, -12.0], [20.0, -0.2], [0.4, -0.2]])],
        paths: &[(Mat::Concrete, &[[8.4, -0.5], [8.4, -13.15]], 1.4)],
        lot: &[[-480.2, -247.9], [-492.6, -247.2], [-492.9, -224.5], [-480.8, -224.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
