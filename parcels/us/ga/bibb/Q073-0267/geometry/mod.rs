//! 586 Orange Street Lane: a large house of about 1900 with a steep roof in many gables, brick chimneys, a long porch with a rounded corner and a deck on the flat roof of its low wing.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0267"],
    address: "586 Orange St Lane",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roofs, chimneys, machines on the roof, deck, tree in front, fence",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Rounded corner of the porch",
            known: Known::Measured,
            from: "The county's outline of 2022",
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

crate::home_detail!(Vec2::new(-659.0, 581.9));

pub static HOME: Home = Home {
    at: [-671.87, 573.88, 90.3],
    floor: 32.85,
    coat: Coat {
        wall: C(0xe4ddcc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8076),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 4.2, 13.0, 20.2], 7.8, 0.35, Crown::Hip(11.6)),
        Part::new([6.1, 20.2, 13.0, 27.4], 4.2, 0.35, Crown::Hip(5.4)),
        Part::new([6.1, 27.4, 13.0, 33.0], 2.2, 0.12, Crown::Flat(0.0)),
        Part::new([7.4, 4.1, 13.1, 11.0], 7.8, 0.4, Crown::Deep(11.4)).on(7.4),
        Part::new([0.6, 9.8, 6.6, 15.0], 7.8, 0.35, Crown::Wide(11.2)).on(7.4),
    ],
    walls: &[
        (
            On::Front(4.2),
            &[
                hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15]),
                sash(&[2.24, 8.39, 11.46], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.2),
            &[
                sash(&[2.0, 4.6], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.24, 5.31, 8.39, 11.46], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.7),
            &[
                sash(&[5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (On::Left(6.1), &[sash(&[22.0, 25.6], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Right(13.0),
            &[sash(&[22.0, 25.6], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Back(33.0),
            &[
                hole(Kind::Glazed, &[11.28], 0.45, [0.0, 2.1]),
                sash(&[7.82], 0.42, [0.65, 1.85]).panes([2, 1]),
            ],
        ),
        (On::Left(6.1), &[sash(&[28.8, 31.6], 0.42, [0.65, 1.85]).panes([2, 1])]),
        (
            On::Right(13.0),
            &[sash(&[28.8, 31.6], 0.42, [0.65, 1.85]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.2, 12.9, 4.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.5),
            post: Post::Turned(0.12),
            posts: &[
                [1.1, 0.5],
                [3.98, 0.5],
                [4.95, 0.5],
                [7.05, 0.5],
                [9.72, 0.5],
                [12.6, 0.5],
                [1.1, 4.1],
                [12.6, 4.1],
            ],
            rails: &[
                &[[1.3, 0.5], [3.78, 0.5]],
                &[[4.18, 0.5], [4.75, 0.5]],
                &[[7.25, 0.5], [9.52, 0.5]],
                &[[9.92, 0.5], [12.4, 0.5]],
                &[[1.1, 0.7], [1.1, 3.9]],
                &[[12.6, 0.7], [12.6, 3.9]],
            ],
            steps: &[([6.0, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.47, 33.0, 12.08, 34.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.28, 34.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.4, 14.4],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.0, 11.6],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.0, -1.3], [6.0, -3.95]], 1.4)],
        shrubs: &[
            ([1.1, -1.1], 0.5, 1.23, Mat::DarkLeaf),
            ([2.2, -2.2], 0.5, 1.31, Mat::DarkLeaf),
            ([2.2, -1.1], 0.5, 1.11, Mat::DarkLeaf),
            ([1.1, -2.2], 0.5, 1.25, Mat::DarkLeaf),
            ([3.3, -2.2], 0.5, 1.28, Mat::DarkLeaf),
            ([3.3, -1.1], 0.5, 1.31, Mat::DarkLeaf),
        ],
        trees: &[[-638.0, 576.5, 3.5, 17.3]],
        lot: &[[-634.6, 573.2], [-674.9, 573.5], [-674.6, 588.2], [-634.5, 588.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
