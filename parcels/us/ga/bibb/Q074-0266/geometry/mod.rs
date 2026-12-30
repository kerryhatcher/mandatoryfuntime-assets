//! 1023 Magnolia Street: a tall yellow wooden house of 1901 with white trim and a red roof: a pointed gable with an arched window looks over a porch on round columns that goes round its left side.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0266"],
    address: "1023 Magnolia St",
    evidence: &[
        Evidence {
            what: "Height and thickness of the brick edging",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Yellow boards, gable with an arched window, porch on round columns with a rail, on a brick base, drive at the left",
            known: Known::Seen,
            from: "Photo of the county assessor of 2014",
        },
        Evidence {
            what: "Brick base, steps at the right, low brick edge, trees that hide the front",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Red roof, low part behind, drive and parking place",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch along the front and the left side",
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

crate::home_detail!(Vec2::new(-708.2, 270.7));

pub static HOME: Home = Home {
    at: [-705.45, 285.61, -32.5],
    floor: 19.50,
    coat: Coat {
        wall: C(0xe0d097),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf5f3ea),
        shutter: C(0x2a302e),
        roof: C(0x9a4640),
        door: C(0xe8e2d0),
    },
    parts: &[
        Part::new([2.6, 3.9, 9.9, 17.0], 7.4, 0.35, Crown::Hip(10.8)),
        Part::new([2.8, 17.0, 9.8, 23.1], 3.7, 0.35, Crown::Deep(5.7)),
        Part::new([3.3, 3.9, 9.1, 10.0], 7.4, 0.5, Crown::Deep(10.5)).on(7.2),
    ],
    walls: &[
        (On::Front(3.9), &[hole(Kind::Glazed, &[8.3], 0.48, [0.0, 2.15])]),
        (On::Back(17.0), &[sash(&[4.43, 8.08], 0.46, [4.45, 6.4]).panes([1, 1])]),
        (
            On::Left(2.6),
            &[
                sash(&[5.54, 8.81, 12.09, 15.36], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.27, 15.42], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.9),
            &[
                sash(&[5.54, 8.81, 12.09, 15.36], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.54, 8.81, 12.09, 15.36], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.1),
            &[
                hole(Kind::Glazed, &[8.05], 0.45, [0.0, 2.1]),
                sash(&[4.55], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.3], 0.36, [4.05, 4.8]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.8),
            &[sash(&[18.52, 21.58], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(9.8),
            &[sash(&[18.52, 21.58], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[4.0, 6.1], 0.52, [0.3, 2.7]).panes([1, 1]),
                sash(&[4.3, 5.4, 8.3], 0.46, [4.5, 6.5]).panes([1, 1]),
                hole(Kind::Arched(3), &[6.2], 0.35, [8.3, 8.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.6, 9.9, 3.9],
            y: [-0.06, 2.95],
            beam: 0.45,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.5, 0.9],
                [2.78, 0.9],
                [5.05, 0.9],
                [7.25, 0.9],
                [9.35, 0.9],
                [0.5, 3.8],
                [9.6, 3.8],
            ],
            rails: &[
                &[[0.7, 0.9], [2.58, 0.9]],
                &[[2.98, 0.9], [4.85, 0.9]],
                &[[5.25, 0.9], [7.05, 0.9]],
                &[[0.5, 1.1], [0.5, 3.6]],
                &[[9.6, 1.1], [9.6, 3.6]],
            ],
            steps: &[([8.3, 0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 3.9, 2.6, 10.8],
            y: [-0.06, 2.95],
            beam: 0.45,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[0.5, 4.2], [0.5, 6.37], [0.5, 8.53], [0.5, 10.7], [2.3, 10.5]],
            rails: &[
                &[[0.5, 4.4], [0.5, 6.17]],
                &[[0.5, 6.57], [0.5, 8.33]],
                &[[0.5, 8.73], [0.5, 10.5]],
                &[[0.7, 10.5], [2.1, 10.5]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.25, 23.1, 8.85, 24.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.05, 24.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.6, 11.5],
        half: [0.5, 0.4],
        top: 12.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        walls: &[(&[[-0.04, -5.18], [5.34, -6.59]], 0.22, 0.4, Mat::RedBrick)],
        paved: &[
            (Mat::Concrete, &[[-2.7, -9.5], [-0.5, -9.5], [-0.5, 20.0], [-2.7, 20.0]]),
            (Mat::Concrete, &[[-2.7, 20.0], [2.2, 20.0], [2.2, 27.0], [-2.7, 27.0]]),
        ],
        paths: &[(Mat::Concrete, &[[8.3, -0.9], [8.3, -6.3]], 1.4)],
        shrubs: &[
            ([1.4, -0.2], 0.9, 1.2, Mat::DarkLeaf),
            ([2.9, -0.2], 0.9, 1.2, Mat::DarkLeaf),
            ([4.4, -0.2], 0.9, 1.2, Mat::DarkLeaf),
            ([5.9, -0.2], 0.9, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-723.0, 256.5, 2.0, 3.5], [-717.0, 256.5, 2.5, 2.7]],
        lot: &[[-716.0, 250.5], [-725.4, 256.2], [-707.5, 285.5], [-697.2, 279.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
