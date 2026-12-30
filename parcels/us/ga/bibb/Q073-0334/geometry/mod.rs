//! 1375 Forsyth St: a long narrow house with cream columns on brick piers and a red porch roof.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0334"],
    address: "1375 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick piers, porch columns and hanging lights",
            known: Known::Seen,
            from: "Photo of the county assessor of 2010",
        },
        Evidence {
            what: "Three chimneys, concrete approach and side drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Unseen openings, exact post spacing, planting sizes and hidden roof junctions",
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

crate::home_detail!(Vec2::new(-1123.3, 808.7));

pub static HOME: Home = Home {
    at: [-1125.84, 820.66, -13.4],
    floor: 25.59,
    coat: Coat {
        wall: C(0x655046),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf7e8c9),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.77, 3.0, 8.9, 20.0], 4.12, 0.35, Crown::Hip(6.6)),
        Part::new([0.77, 20.0, 8.9, 25.78], 3.1, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[4.9], 0.48, [0.0, 2.15]),
                sash(&[2.12, 7.55], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.77),
            &[sash(&[4.7, 8.1, 11.5, 14.9, 18.3], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(8.9),
            &[sash(&[4.7, 8.1, 11.5, 14.9, 18.3], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(25.78),
            &[
                hole(Kind::Glazed, &[4.84], 0.45, [0.0, 2.1]),
                sash(&[2.12, 7.55], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.77), &[sash(&[21.45, 24.34], 0.46, [0.65, 2.55])]),
        (On::Right(8.9), &[sash(&[21.45, 24.34], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.77, 0.0, 8.9, 3.0],
            y: [-0.06, 2.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.0),
            post: Post::Pier(0.15, 1.05),
            posts: &[
                [1.07, 0.3],
                [3.58, 0.3],
                [6.09, 0.3],
                [8.6, 0.3],
                [1.07, 2.9],
                [8.6, 2.9],
            ],
            rails: &[
                &[[1.27, 0.3], [3.38, 0.3]],
                &[[6.29, 0.3], [8.4, 0.3]],
                &[[1.07, 0.5], [1.07, 2.7]],
                &[[8.6, 0.5], [8.6, 2.7]],
            ],
            steps: &[([4.9, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.04, 25.78, 5.64, 26.88],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.84, 26.88], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [8.74, 6.31],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.1, 7.11],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.28, 16.49],
            half: [0.5, 0.4],
            top: 7.5,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-2.4, -8.0], [-0.1, -8.0], [-0.1, 23.0], [-2.4, 23.0]])],
        paths: &[(Mat::Concrete, &[[4.9, -1.5], [4.9, -9.65]], 1.4)],
        shrubs: &[
            ([3.3, -2.2], 0.5, 1.2, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 1.15, Mat::DarkLeaf),
            ([6.6, -2.2], 0.5, 0.62, Mat::DarkLeaf),
            ([6.6, -1.1], 0.5, 0.86, Mat::DarkLeaf),
            ([9.9, -1.1], 0.5, 0.78, Mat::DarkLeaf),
            ([8.8, -2.2], 0.5, 0.72, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 0.77, Mat::DarkLeaf),
            ([7.7, -2.2], 0.5, 0.63, Mat::DarkLeaf),
        ],
        trees: &[
            [-1119.5, 794.5, 3.5, 12.1],
            [-1115.5, 807.0, 1.5, 9.9],
            [-1110.5, 823.5, 2.0, 6.3],
            [-1113.5, 813.5, 1.5, 9.4],
            [-1112.5, 821.0, 2.0, 7.1],
        ],
        lot: &[[-1119.6, 788.5], [-1132.0, 792.1], [-1123.2, 826.7], [-1109.1, 826.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
