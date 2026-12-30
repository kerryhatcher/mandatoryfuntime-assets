//! 990 Georgia Avenue: the Harris-Hall-Bennett House of 1902: cream stucco behind four tall columns under a carved cornice, at the corner of Nisbet Place.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0228"],
    address: "990 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream stucco, four round columns of two storeys, carved grey cornice, oval window over an arched double door of dark wood, paired tall windows, base and steps of rough pale stone, clipped tree and shrub",
            known: Known::Seen,
            from: "Photo of 2022 on Wikimedia Commons",
        },
        Evidence {
            what: "Grey hip roof with flat middle, chimneys, white porch behind",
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

crate::home_detail!(Vec2::new(-655.0, 78.7));

pub static HOME: Home = Home {
    at: [-655.12, 64.93, 151.3],
    floor: 28.68,
    coat: Coat {
        wall: C(0xe6dcc3),
        boards: None,
        base: C(0xc9c3b2),
        trim: C(0xb9b4b4),
        shutter: C(0x2a302e),
        roof: C(0x74777a),
        door: C(0x3a2318),
    },
    parts: &[
        Part::new([0.6, 3.4, 13.6, 20.6], 8.58, 0.02, Crown::Bare),
        Part::new(
            [0.6, 0.0, 13.6, 20.6],
            8.6,
            0.35,
            Crown::Deck([4.6, 6.0, 9.6, 15.0], 11.4),
        )
        .on(8.38),
        Part::new([0.6, 20.6, 13.6, 23.46], 8.2, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[7.1], 0.48, [0.0, 2.15]),
                sash(&[2.23, 5.47, 8.72, 11.97], 0.46, [0.65, 2.48]),
                sash(&[2.23, 5.47, 8.72, 11.97], 0.46, [6.45, 8.13]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [0.65, 2.48]),
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [3.63, 5.3]),
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [6.45, 8.13]),
            ],
        ),
        (
            On::Right(13.6),
            &[
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [0.65, 2.48]),
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [3.63, 5.3]),
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [6.45, 8.13]),
            ],
        ),
        (
            On::Back(23.46),
            &[
                hole(Kind::Glazed, &[8.72], 0.45, [0.0, 2.1]),
                sash(&[2.23, 5.47, 11.97], 0.46, [0.65, 2.35]),
                sash(&[2.23, 5.47, 8.72, 11.97], 0.46, [3.5, 5.05]),
                sash(&[2.23, 5.47, 8.72, 11.97], 0.46, [6.2, 7.75]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[22.03], 0.46, [0.65, 2.35]),
                sash(&[22.03], 0.46, [3.5, 5.05]),
                sash(&[22.03], 0.46, [6.2, 7.75]),
            ],
        ),
        (
            On::Right(13.6),
            &[
                sash(&[22.03], 0.46, [0.65, 2.35]),
                sash(&[22.03], 0.46, [3.5, 5.05]),
                sash(&[22.03], 0.46, [6.2, 7.75]),
            ],
        ),
        (On::Front(3.4), &[hole(Kind::Fixed([1, 1]), &[7.1], 0.42, [5.2, 6.7])]),
    ],
    // The plate of the National Register beside the door. Its words are in `data/inscriptions.txt`.
    signs: &[Plate {
        on: On::Front(3.4),
        at: [7.92, 1.6],
        text: "",
        dot: 0.01,
        mat: Mat::Trim,
        board: Plank::Flat(0.18, 0.22, C(0x6b5433)),
    }],
    porches: &[
        Porch {
            deck: [0.6, 0.0, 13.6, 3.4],
            y: [-0.06, 8.2],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Doric(0.38),
            posts: &[
                [0.9, 0.3],
                [3.38, 0.3],
                [5.86, 0.3],
                [8.34, 0.3],
                [10.82, 0.3],
                [13.3, 0.3],
                [0.9, 3.3],
                [13.3, 3.3],
            ],
            steps: &[([7.1, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.92, 23.46, 9.53, 24.56],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[7.98, 23.51], [7.98, 24.5], [9.47, 24.5], [9.47, 23.51]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.3, 20.0],
            half: [0.5, 0.4],
            top: 13.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.7, 10.3],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.2, 16.2],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.1, -1.5], [7.1, -14.4]], 1.4)],
        shrubs: &[
            ([1.6, -1.4], 1.0, 2.3, Mat::DarkLeaf),
            ([12.8, -1.4], 0.9, 2.3, Mat::DarkLeaf),
        ],
        trees: &[[-640.0, 94.5, 2.5, 2.5], [-653.0, 63.0, 2.0, 2.8]],
        lot: &[
            [-662.1, 61.1],
            [-668.1, 65.4],
            [-642.8, 110.7],
            [-632.0, 107.7],
            [-642.7, 85.3],
            [-655.7, 57.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
