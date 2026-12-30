//! 1031 Magnolia Street: a narrow pale gray wooden house of 1901 with dark red shutters: two floors under a gable with a small arched window, and a porch on thin white posts above brick steps with white rails.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0265"],
    address: "1031 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray boards, dark red shutters, porch on thin posts in pairs, brick steps with white rails, low part at the right side",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Gable with its arched window and a triangle of boards, brick base, walk",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Pale red metal roof, gray roof of the porch",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch across the front, small rooms at the right side",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Openings on sides hidden from view",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-719.8, 276.4));

pub static HOME: Home = Home {
    at: [-718.33, 288.84, -32.2],
    floor: 19.79,
    coat: Coat {
        wall: C(0xb3b9b8),
        boards: Some(0.14),
        base: C(0x6e4a3e),
        trim: C(0xf4f4f0),
        shutter: C(0x5e2a2e),
        roof: C(0xb4655c),
        door: C(0x6a2a2c),
    },
    parts: &[
        Part::new([0.9, 1.9, 8.1, 20.1], 6.8, 0.35, Crown::Hip(10.2)),
        Part::new([8.1, 7.4, 9.7, 15.2], 2.7, 0.35, Crown::Shed(On::Left(0.0), 3.5)),
        Part::new([0.9, 1.9, 8.1, 9.5], 6.8, 0.5, Crown::Deep(10.1)).on(6.6),
    ],
    walls: &[
        (On::Front(1.9), &[hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.1),
            &[
                hole(Kind::Glazed, &[6.3], 0.45, [0.0, 2.1]),
                sash(&[2.7], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[2.7, 6.3], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[3.42, 6.45, 9.48, 12.52, 15.55, 18.58], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[3.42, 6.45, 9.48, 12.52, 15.55, 18.58], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Right(8.1),
            &[
                sash(&[3.25, 5.95, 16.35, 18.85], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[3.42, 6.45, 9.48, 12.52, 15.55, 18.58], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Front(7.4),
            &[sash(&[8.9], 0.46, [0.65, 2.35]).panes([1, 1]).shutters()],
        ),
        (On::Back(15.2), &[sash(&[8.9], 0.46, [0.65, 2.35]).panes([1, 1])]),
        (
            On::Right(9.7),
            &[sash(&[8.7, 11.3, 13.9], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Front(1.9),
            &[
                sash(&[2.3, 4.4], 0.46, [0.3, 2.6]).panes([1, 1]).shutters(),
                sash(&[3.0, 3.95], 0.42, [4.2, 6.1]).panes([1, 1]),
                sash(&[6.7], 0.44, [4.2, 6.1]).panes([1, 1]).shutters(),
                hole(Kind::Arched(2), &[4.5], 0.25, [8.0, 8.45]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.9, -0.3, 8.1, 1.9],
            y: [-0.06, 2.9],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.07),
            posts: &[
                [1.2, 0.0],
                [2.85, 0.0],
                [4.5, 0.0],
                [5.55, 0.0],
                [7.65, 0.0],
                [1.2, 1.8],
                [7.8, 1.8],
            ],
            rails: &[
                &[[1.4, 0.0], [2.65, 0.0]],
                &[[3.05, 0.0], [4.3, 0.0]],
                &[[4.7, 0.0], [5.35, 0.0]],
                &[[1.2, 0.2], [1.2, 1.6]],
                &[[7.8, 0.2], [7.8, 1.6]],
            ],
            steps: &[([6.6, -0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.5, 20.1, 7.1, 21.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.3, 21.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.4, 8.6],
        half: [0.5, 0.4],
        top: 11.7,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.6, -1.8], [6.6, -10.2]], 1.4)],
        shrubs: &[
            ([1.0, -1.6], 1.0, 1.7, Mat::DarkLeaf),
            ([2.6, -1.4], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-728.0, 266.5, 2.0, 6.9], [-730.0, 260.0, 2.0, 3.8]],
        lot: &[[-725.4, 256.2], [-735.2, 262.2], [-717.3, 291.4], [-707.5, 285.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
