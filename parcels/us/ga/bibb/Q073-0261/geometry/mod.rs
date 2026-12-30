//! 526 Orange Street: a long narrow blue-gray wooden house of 1890 under a pale metal roof with a small gable over its front. Its porch has thin white posts with sawn brackets, and steep steps lead down to the street between brick walls.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0261"],
    address: "526 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue-gray boards, white trim, porch with sawn brackets and stick rail, door with a pane over it, small windows above, brick walls at the sidewalk, steps",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "The same front when it was cream; chimney",
            known: Known::Seen,
            from: "Photo of the county assessor of 2017",
        },
        Evidence {
            what: "Pale metal roof, long ridge, flat roof of the porch, chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 21 feet, porch of 12 feet, part of 16 feet behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-747.0, 469.7));

pub static HOME: Home = Home {
    at: [-760.99, 466.59, 77.0],
    floor: 36.16,
    coat: Coat {
        wall: C(0x74849b),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf4f4f1),
        shutter: C(0x2a302e),
        roof: C(0xb9c0c4),
        door: C(0xe8e6df),
    },
    parts: &[
        Part::new([2.4, 4.9, 9.1, 20.2], 7.1, 0.35, Crown::Hip(11.0)),
        Part::new([3.9, 20.2, 9.1, 23.4], 7.0, 0.35, Crown::Hip(8.4)),
        Part::new([4.1, 4.6, 7.5, 8.5], 7.4, 0.3, Crown::Deep(9.0)).on(7.0),
    ],
    walls: &[
        (On::Front(4.9), &[hole(Kind::Glazed, &[3.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.2),
            &[
                sash(&[3.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.1], 0.46, [4.3, 6.25]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[6.43, 9.49, 12.55, 15.61, 18.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.43, 9.49, 12.55, 15.61, 18.67], 0.46, [4.3, 6.25]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[6.43, 9.49, 12.55, 15.61, 18.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.43, 9.49, 12.55, 15.61, 18.67], 0.46, [4.3, 6.25]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.4),
            &[
                hole(Kind::Glazed, &[7.8], 0.45, [0.0, 2.1]),
                sash(&[5.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.2, 7.8], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (
            On::Left(3.9),
            &[
                sash(&[21.8], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.8], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[21.8], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.8], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (
            On::Front(4.9),
            &[
                sash(&[5.6, 7.6], 0.45, [0.3, 2.6]).panes([1, 1]),
                sash(&[4.2, 7.3], 0.42, [4.8, 6.2]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.9, 0.7, 9.5, 4.9],
            y: [-0.06, 3.35],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [2.2, 1.0],
                [2.85, 1.0],
                [4.95, 1.0],
                [6.87, 1.0],
                [9.2, 1.0],
                [2.2, 2.9],
                [2.2, 4.8],
                [9.2, 2.9],
                [9.2, 4.8],
            ],
            rails: &[
                &[[5.15, 1.0], [6.67, 1.0]],
                &[[7.07, 1.0], [9.0, 1.0]],
                &[[2.2, 1.2], [2.2, 2.7]],
                &[[2.2, 3.1], [2.2, 4.6]],
                &[[9.2, 1.2], [9.2, 2.7]],
                &[[9.2, 3.1], [9.2, 4.6]],
            ],
            steps: &[([3.9, 0.7], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.0, 23.4, 8.6, 24.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.8, 24.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [7.0, 16.1],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.4, 7.4],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.9, -0.8], [3.9, -3.95]], 1.3)],
        trees: &[[-728.5, 468.5, 4.0, 15.7]],
        lot: &[[-722.3, 459.7], [-766.0, 470.7], [-763.3, 479.6], [-719.2, 468.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
