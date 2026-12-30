//! 886-892 Mulberry St: a low office of 1959 in red brick under a flat white roof, with dark red awnings behind, three walks over its lawn and a sign between piers of brick.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0204"],
    address: "886-892 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white roof, walks, awnings behind, windows with white frames, yard",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sign: 1.9 by 1.37 m, brick with a white panel",
            known: Known::Seen,
            from: "Drawing of 2024 in papers of the county's design review",
        },
        Evidence {
            what: "Where on the lawn the sign stands, and the doors and windows of the front",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-485.0, 8.8));

pub static HOME: Home = Home {
    at: [-472.84, 0.76, 179.7],
    floor: 14.95,
    coat: Coat {
        wall: C(0x97503d),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0eee7),
        shutter: C(0x2a302e),
        roof: C(0xe6e5e1),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 0.0, 26.8, 16.4], 3.9, 0.12, Crown::Flat(0.0))],
    // The sign of brick with its white panel, and the dark red awnings behind.
    lumps: &[
        ([3.0, -5.0, 4.9, -4.6], -0.75, 0.62, C(0x8a4a38)),
        ([3.3, -5.04, 4.6, -5.0], -0.3, 0.52, C(0xf2f2ef)),
        ([3.4, -5.07, 4.5, -5.04], -0.05, 0.3, C(0x26365e)),
        ([2.4, 16.4, 4.4, 17.3], 2.35, 2.6, C(0x7a2530)),
        ([22.6, 16.4, 24.6, 17.3], 2.35, 2.6, C(0x7a2530)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[13.4], 0.48, [0.0, 2.15]),
                sash(
                    &[1.49, 4.47, 7.44, 10.42, 16.38, 19.36, 22.33, 25.31],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Back(16.4),
            &[
                hole(Kind::Glazed, &[13.4], 0.45, [0.0, 2.1]),
                sash(
                    &[1.49, 4.47, 7.44, 10.42, 16.38, 19.36, 22.33, 25.31],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.64, 4.92, 8.2, 11.48, 14.76], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(26.8),
            &[sash(&[1.64, 4.92, 8.2, 11.48, 14.76], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.6, -1.1, 14.2, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.4, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.6, 16.4, 14.2, 17.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.4, 17.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[0.0, 18.0], [26.8, 18.0], [26.8, 34.0], [0.0, 34.0]])],
        paths: &[(Mat::Concrete, &[[13.4, -1.5], [13.4, -4.9]], 1.4)],
        lot: &[
            [-469.8, -3.5],
            [-498.5, -2.6],
            [-498.6, 27.8],
            [-498.3, 36.6],
            [-481.2, 36.7],
            [-468.4, 37.3],
            [-469.3, 16.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
