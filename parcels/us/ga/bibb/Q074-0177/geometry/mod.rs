//! 377 Cotton Ave: a matched pair of shops, 377 and 373: marble below, brown brick with a marble tablet above, a cornice on brackets, and green panelled shop fronts.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0177"],
    address: "377 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Marble, brown brick, tablets with a wreath, windows, cornice, green shop fronts with double doors, gold numbers",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The shop windows slant back to the doors; here they are flush",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-77.0, 103.0));

pub static HOME: Home = Home {
    at: [-67.40, 111.60, -56.1],
    floor: 1.95,
    coat: Coat {
        wall: C(0xb39f84),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x2f6a57),
    },
    parts: &[Part::new([0.0, 0.0, 13.98, 27.0], 8.6, 0.0, Crown::Flat(0.0))],
    lumps: &[
        ([0.0, -0.14, 0.55, 0.0], -0.3, 8.7, C(0xe3ded3)),
        ([6.44, -0.14, 6.99, 0.0], -0.3, 8.7, C(0xe3ded3)),
        ([0.55, -0.1, 6.44, 0.0], 3.3, 4.5, C(0xe3ded3)),
        ([2.0, -0.06, 5.0, 0.0], 7.1, 7.65, C(0xe3ded3)),
        ([3.3, -0.1, 3.7, -0.02], 7.2, 7.55, C(0x3a3f45)),
        ([-0.03, -0.45, 7.02, 0.0], 8.55, 8.75, C(0xe3ded3)),
        ([-0.02, -0.3, 7.01, 0.0], 8.2, 8.38, C(0xe3ded3)),
        ([0.3, -0.25, 0.55, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([1.1, -0.25, 1.35, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([1.9, -0.25, 2.15, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([2.7, -0.25, 2.95, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([3.5, -0.25, 3.75, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([4.3, -0.25, 4.55, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([5.1, -0.25, 5.35, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([5.9, -0.25, 6.15, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([6.7, -0.25, 6.95, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([0.62, -0.12, 0.88, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([2.22, -0.12, 2.48, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([4.52, -0.12, 4.78, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([6.12, -0.12, 6.38, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([0.9, -0.09, 2.2, 0.0], -0.2, 0.5, C(0x3f7a66)),
        ([4.8, -0.09, 6.1, 0.0], -0.2, 0.5, C(0x3f7a66)),
        ([6.99, -0.14, 7.54, 0.0], -0.3, 8.7, C(0xe3ded3)),
        ([13.43, -0.14, 13.98, 0.0], -0.3, 8.7, C(0xe3ded3)),
        ([7.54, -0.1, 13.43, 0.0], 3.3, 4.5, C(0xe3ded3)),
        ([8.99, -0.06, 11.99, 0.0], 7.1, 7.65, C(0xe3ded3)),
        ([10.29, -0.1, 10.69, -0.02], 7.2, 7.55, C(0x3a3f45)),
        ([6.96, -0.45, 14.01, 0.0], 8.55, 8.75, C(0xe3ded3)),
        ([6.97, -0.3, 14.0, 0.0], 8.2, 8.38, C(0xe3ded3)),
        ([7.29, -0.25, 7.54, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([8.09, -0.25, 8.34, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([8.89, -0.25, 9.14, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([9.69, -0.25, 9.94, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([10.49, -0.25, 10.74, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([11.29, -0.25, 11.54, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([12.09, -0.25, 12.34, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([12.89, -0.25, 13.14, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([13.69, -0.25, 13.94, 0.0], 8.38, 8.55, C(0xe3ded3)),
        ([7.61, -0.12, 7.87, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([9.21, -0.12, 9.47, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([11.51, -0.12, 11.77, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([13.11, -0.12, 13.37, 0.0], -0.2, 3.3, C(0x3f7a66)),
        ([7.89, -0.09, 9.19, 0.0], -0.2, 0.5, C(0x3f7a66)),
        ([11.79, -0.09, 13.09, 0.0], -0.2, 0.5, C(0x3f7a66)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [3.5, 2.62],
            text: "377",
            dot: 0.022,
            mat: Mat::Gold,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [10.49, 2.62],
            text: "373",
            dot: 0.022,
            mat: Mat::Gold,
            board: Plank::None,
        },
    ],
    units: &[([12.0, 17.0], 8.65), ([8.0, 21.0], 8.65), ([5.0, 12.0], 8.65)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[2.75, 4.25, 9.74, 11.24], 0.55, [4.75, 6.75]).panes([2, 2]),
            hole(Kind::Fixed([1, 1]), &[1.55, 5.45, 8.54, 12.44], 0.62, [0.55, 2.35]),
            hole(Kind::Fixed([2, 1]), &[1.55, 5.45, 8.54, 12.44], 0.62, [2.5, 3.2]),
            hole(Kind::Fixed([2, 1]), &[3.5, 10.49], 1.0, [2.5, 3.2]),
            hole(Kind::Glazed, &[3.0], 0.5, [0.0, 2.3]),
            hole(Kind::Glazed, &[4.0], 0.5, [0.0, 2.3]),
            hole(Kind::Glazed, &[9.99], 0.5, [0.0, 2.3]),
            hole(Kind::Glazed, &[10.99], 0.5, [0.0, 2.3]),
        ],
    )],
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};
