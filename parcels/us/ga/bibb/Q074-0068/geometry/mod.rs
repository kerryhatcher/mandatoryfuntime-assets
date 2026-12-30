//! 990 Walnut Street: a house of 1891, built up anew after 2020, under a dark roof with gables above a lawn with old steps.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0068"],
    address: "990 Walnut St",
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
            what: "The dark roof, the chimney, the steps and the walls at the pavement",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The heights: the survey of 2019 to 2020 has no roof here",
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

crate::home_detail!(Vec2::new(-672.7, -184.8));

pub static HOME: Home = Home {
    at: [-667.13, -192.45, -179.0],
    floor: 16.60,
    coat: Coat {
        wall: C(0xd6d6cf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x3f4144),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.2, 2.6, 11.6, 15.2], 3.4, 0.35, Crown::Hip(7.4))],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[5.9], 0.48, [0.0, 2.15]),
                sash(&[1.62, 4.48, 7.33, 10.17], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(15.2),
            &[
                hole(Kind::Glazed, &[7.33], 0.45, [0.0, 2.1]),
                sash(&[1.62, 4.48, 10.17], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.2), &[sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [0.65, 2.75])]),
        (
            On::Right(11.6),
            &[sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.2, 11.6, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Turned(0.09),
            posts: &[
                [0.5, 0.5],
                [3.2, 0.5],
                [4.85, 0.5],
                [6.95, 0.5],
                [8.6, 0.5],
                [11.3, 0.5],
                [0.5, 2.5],
                [11.3, 2.5],
            ],
            rails: &[
                &[[0.7, 0.5], [3.0, 0.5]],
                &[[3.4, 0.5], [4.65, 0.5]],
                &[[7.15, 0.5], [8.4, 0.5]],
                &[[8.8, 0.5], [11.1, 0.5]],
                &[[0.5, 0.7], [0.5, 2.3]],
                &[[11.3, 0.7], [11.3, 2.3]],
            ],
            steps: &[([5.9, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.53, 15.2, 8.12, 16.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.33, 16.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.6, 12.6],
        half: [0.5, 0.4],
        top: 8.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.9, -1.3], [5.9, -12.2]], 1.4)],
        walls: &[(&[[0.4, -13.7], [5.1, -13.7]], 0.3, 0.6, Mat::Concrete)],
        trees: &[[-677.5, -169.0, 7.0, 18.3], [-679.0, -163.0, 7.0, 17.2]],
        lot: &[
            [-667.5, -206.0],
            [-683.3, -206.0],
            [-683.5, -195.7],
            [-681.9, -162.5],
            [-665.5, -153.6],
            [-666.8, -193.2],
            [-667.2, -195.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
