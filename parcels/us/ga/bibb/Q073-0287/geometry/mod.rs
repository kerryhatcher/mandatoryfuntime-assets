//! 1314 Hardeman Ave: a flat-roofed shop building of 1974 with a raised part at its door, car parks on three sides and a row of round shrubs along its wall.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0287"],
    address: "1314 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-1092.2, 549.8));

pub static HOME: Home = Home {
    at: [-1087.86, 535.80, 164.2],
    floor: 28.81,
    coat: Coat {
        wall: C(0xb79a7e),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xd6d3ca),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.5, 16.6, 24.2], 3.1, 0.12, Crown::Flat(0.0)),
        Part::new([3.8, 0.8, 12.6, 12.0], 4.6, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(1.5), &[sash(&[1.8, 14.6], 0.46, [0.65, 2.55])]),
        (
            On::Back(24.2),
            &[
                hole(Kind::Glazed, &[8.3], 0.45, [0.0, 2.1]),
                sash(&[1.66, 4.98, 11.62, 14.94], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(
                &[3.12, 6.36, 9.61, 12.85, 16.09, 19.34, 22.58],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Right(16.6),
            &[sash(
                &[3.12, 6.36, 9.61, 12.85, 16.09, 19.34, 22.58],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Front(0.8),
            &[
                hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15]),
                sash(&[5.27, 11.13], 0.46, [0.65, 2.75]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [7.4, -0.3, 9.0, 0.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.2, -0.3], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.5, 24.2, 9.1, 25.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.3, 25.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[[-1.5, -14.0], [17.5, -14.0], [17.5, -0.8], [-1.5, -0.8]],
        )],
        paths: &[
            (Mat::WhitePaint, &[[1.0, -9.0], [2.4, -13.6]], 0.1),
            (Mat::WhitePaint, &[[4.1, -9.0], [5.5, -13.6]], 0.1),
            (Mat::WhitePaint, &[[7.2, -9.0], [8.6, -13.6]], 0.1),
            (Mat::WhitePaint, &[[10.3, -9.0], [11.7, -13.6]], 0.1),
            (Mat::WhitePaint, &[[13.4, -9.0], [14.8, -13.6]], 0.1),
            (Mat::WhitePaint, &[[16.5, -9.0], [17.9, -13.6]], 0.1),
        ],
        shrubs: &[
            ([-1.0, 2.5], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 4.6], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 6.7], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 8.8], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 10.9], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 13.0], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 15.1], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 17.2], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 19.3], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 21.4], 0.5, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1084.5, 577.5, 1.5, 9.5],
            [-1111.5, 543.5, 4.0, 4.4],
            [-1116.0, 541.5, 3.5, 4.4],
            [-1106.0, 568.0, 2.5, 4.2],
        ],
        lot: &[[-1077.8, 517.4], [-1124.4, 530.5], [-1109.9, 584.3], [-1063.3, 572.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
