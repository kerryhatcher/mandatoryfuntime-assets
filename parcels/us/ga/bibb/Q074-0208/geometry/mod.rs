//! 360 Spring St: a low building of 1963 under a flat white roof, back from the street behind a lawn, with a car park behind it.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0208"],
    address: "360 Spring St",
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

crate::home_detail!(Vec2::new(-473.1, 77.2));

pub static HOME: Home = Home {
    at: [-488.05, 67.31, 90.1],
    floor: 13.98,
    coat: Coat {
        wall: C(0xa0604c),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xefece4),
        shutter: C(0x2a302e),
        roof: C(0xe9e9e6),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([4.0, 0.0, 15.6, 24.9], 3.0, 0.1, Crown::Flat(0.0)),
        Part::new([0.9, 11.6, 4.0, 24.9], 2.98, 0.1, Crown::Flat(0.0)),
        Part::new([10.3, 24.9, 16.0, 31.7], 2.6, 0.1, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[5.45, 11.25, 14.15], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(24.9), &[sash(&[5.55, 8.65], 0.46, [0.65, 2.55])]),
        (On::Left(4.0), &[sash(&[1.42, 4.27, 7.12, 9.97], 0.46, [0.65, 2.55])]),
        (
            On::Right(15.6),
            &[sash(
                &[1.56, 4.67, 7.78, 10.89, 14.01, 17.12, 20.23, 23.34],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (On::Front(11.6), &[sash(&[2.45], 0.46, [0.65, 2.55])]),
        (On::Back(24.9), &[sash(&[2.45], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.9),
            &[sash(&[13.26, 16.59, 19.91, 23.24], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(31.7),
            &[
                hole(Kind::Glazed, &[14.57], 0.45, [0.0, 2.1]),
                sash(&[11.73], 0.42, [0.65, 2.25]),
            ],
        ),
        (On::Left(10.3), &[sash(&[26.6, 30.0], 0.42, [0.65, 2.25])]),
        (On::Right(16.0), &[sash(&[26.6, 30.0], 0.42, [0.65, 2.25])]),
    ],
    porches: &[
        Porch {
            deck: [7.2, -1.1, 8.8, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.0, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.77, 31.7, 15.38, 32.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.57, 32.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[-1.0, 25.4], [9.6, 25.4], [9.6, 38.0], [-1.0, 38.0]])],
        paths: &[(Mat::Concrete, &[[8.0, -1.5], [8.0, -4.9]], 1.4)],
        shrubs: &[
            ([2.6, 3.0], 0.7, 1.2, Mat::DarkLeaf),
            ([2.6, 6.0], 0.7, 1.2, Mat::DarkLeaf),
            ([2.6, 9.0], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-435.5, 81.0, 5.5, 12.5], [-489.5, 79.0, 1.5, 6.7]],
        lot: &[
            [-461.8, 68.2],
            [-491.7, 68.0],
            [-491.5, 84.1],
            [-480.7, 83.8],
            [-417.3, 83.7],
            [-417.5, 67.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
