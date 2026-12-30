//! 369 Cotton Ave: the south half of a long shop building of painted yellow brick, with two shops: a white one and one in teal with a dark awning.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0178"],
    address: "369 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Yellow painted brick, windows, white shop with dark glass, teal shop with its dark awning, white double door to the floor above",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-65.0, 92.0));

pub static HOME: Home = Home {
    at: [-59.60, 100.00, -55.5],
    floor: 1.75,
    coat: Coat {
        wall: C(0xe6cf9a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 10.07, 23.3], 8.0, 0.0, Crown::Flat(0.0))],
    lumps: &[
        ([-0.02, -0.1, 10.09, 0.0], 7.05, 7.2, C(0xd8c08a)),
        ([-0.02, -0.12, 10.09, 0.0], 7.85, 8.1, C(0xcdb57e)),
        ([0.0, -0.12, 0.35, 0.0], -0.3, 3.6, C(0xf0ece0)),
        ([3.95, -0.12, 4.3, 0.0], -0.3, 3.6, C(0x4f9a94)),
        ([8.0, -0.12, 8.35, 0.0], -0.3, 3.6, C(0x4f9a94)),
        ([-0.02, -0.16, 10.09, 0.0], 3.3, 3.6, C(0x4f8f8a)),
    ],
    awnings: &[Awning {
        on: On::Front(0.0),
        span: [5.5, 7.95],
        top: 3.2,
        down: 0.8,
        out: 0.9,
        edge: 0.22,
        ink: C(0x3a3f45),
    }],
    units: &[([4.0, 9.0], 8.05), ([6.5, 13.0], 8.05), ([4.0, 18.0], 8.05)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[1.5, 3.2, 5.1, 6.8, 8.8], 0.5, [4.7, 6.5]),
            hole(Kind::Fixed([1, 1]), &[1.55], 1.2, [0.55, 2.9]),
            hole(Kind::Glazed, &[3.35], 0.45, [0.0, 2.3]),
            hole(Kind::Glazed, &[4.95], 0.45, [0.0, 2.3]),
            hole(Kind::Fixed([1, 1]), &[6.7], 1.15, [0.55, 2.9]),
            hole(Kind::Door, &[9.2], 0.62, [0.0, 2.2]),
        ],
    )],
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};
