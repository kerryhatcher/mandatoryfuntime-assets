//! 844 Cherry St: a house in yellow-tan boards under grey crossed gables, with a front wing at the left and a porch with white posts at its right.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0718"],
    address: "844 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, front gable, paired windows under a small roof, porch, posts, rail, glazed door, brick base, white steps, brick and timber steps in the lawn, shrubs",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-405.5, 170.5));

pub static HOME: Home = Home {
    at: [-398.85, 161.92, 179.8],
    floor: 8.95,
    coat: Coat {
        wall: C(0xd3b984),
        boards: Some(0.14),
        base: C(0xb79f7c),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x8a8d8e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.77, 1.6, 4.97, 15.1], 6.9, 0.35, Crown::Deep(9.4)),
        Part::new([4.97, 4.05, 8.97, 10.75], 6.9, 0.35, Crown::Wide(8.9)),
        Part::new([8.97, 4.05, 12.68, 15.1], 3.3, 0.35, Crown::Shed(On::Left(0.0), 4.7)),
        Part::new([4.97, 10.75, 8.97, 15.1], 4.3, 0.35, Crown::Shed(On::Front(0.0), 5.7)),
        Part::new([1.4, 1.0, 4.3, 1.65], 2.6, 0.15, Crown::Shed(On::Back(0.0), 3.1)).on(2.5),
    ],
    walls: &[
        (On::Front(1.6), &[sash(&[2.87], 0.36, [7.25, 8.28])]),
        (
            On::Back(15.1),
            &[
                hole(Kind::Glazed, &[2.87], 0.45, [0.0, 2.1]),
                sash(&[2.87], 0.46, [4.2, 6.15]),
                sash(&[2.87], 0.36, [7.25, 8.28]),
            ],
        ),
        (
            On::Left(0.77),
            &[
                sash(&[3.29, 6.66, 10.04, 13.41], 0.46, [0.65, 2.75]),
                sash(&[3.29, 6.66, 10.04, 13.41], 0.46, [4.2, 6.15]),
            ],
        ),
        (On::Right(4.97), &[sash(&[2.7], 0.46, [0.65, 2.75])]),
        (On::Front(4.05), &[hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15])]),
        (On::Left(4.97), &[sash(&[7.4], 0.36, [7.25, 8.0])]),
        (On::Right(8.97), &[sash(&[7.4], 0.36, [7.25, 8.0])]),
        (On::Front(4.05), &[sash(&[10.82], 0.46, [0.65, 2.55])]),
        (On::Back(15.1), &[sash(&[10.82], 0.46, [0.65, 2.55])]),
        (
            On::Right(12.68),
            &[sash(&[5.43, 8.19, 10.96, 13.72], 0.46, [0.65, 2.55])],
        ),
        (On::Back(15.1), &[sash(&[6.97], 0.46, [0.65, 2.75])]),
        (
            On::Front(1.6),
            &[sash(&[2.3, 3.4], 0.46, [0.6, 2.4]), sash(&[2.9], 0.46, [4.3, 6.0])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.97, 1.6, 12.68, 4.05],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.1),
            posts: &[
                [5.27, 1.9],
                [6.15, 1.9],
                [8.25, 1.9],
                [10.01, 1.9],
                [12.38, 1.9],
                [12.38, 3.95],
            ],
            rails: &[
                &[[5.47, 1.9], [5.95, 1.9]],
                &[[8.45, 1.9], [9.81, 1.9]],
                &[[10.21, 1.9], [12.18, 1.9]],
                &[[12.38, 2.1], [12.38, 3.75]],
            ],
            steps: &[([7.2, 1.6], On::Front(0.0), 1.8, Mat::WhitePaint)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.07, 15.1, 3.67, 16.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.87, 16.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.2, 0.1], [7.2, -3.3]], 1.4)],
        shrubs: &[
            ([1.4, -0.0], 0.5, 0.8, Mat::DarkLeaf),
            ([2.8, 0.0], 0.5, 0.8, Mat::DarkLeaf),
            ([4.2, 0.2], 0.5, 0.8, Mat::DarkLeaf),
            ([10.0, 0.6], 0.5, 0.8, Mat::DarkLeaf),
            ([11.4, 0.6], 0.5, 0.8, Mat::DarkLeaf),
        ],
        lot: &[[-398.9, 159.6], [-415.7, 159.8], [-415.9, 178.3], [-399.0, 178.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
