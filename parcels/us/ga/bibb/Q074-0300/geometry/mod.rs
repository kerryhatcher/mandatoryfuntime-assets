//! 994 Magnolia St: a raised cottage of about 1875 in cream boards with a red door, a porch on slim posts across its whole front, two red chimneys and a high dark flight of steps between clipped shrubs.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0300"],
    address: "994 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, porch, posts, rail, door with panes above it, windows, steps, chimneys, two tiers of clipped shrubs, walk",
            known: Known::Seen,
            from: "Photo of the tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-641.3, 296.6));

pub static HOME: Home = Home {
    at: [-641.34, 284.80, 147.0],
    floor: 17.60,
    coat: Coat {
        wall: C(0xf0e6c4),
        boards: Some(0.14),
        base: C(0x4a4e50),
        trim: C(0xf7f5ee),
        shutter: C(0x2a302e),
        roof: C(0x8b8e8d),
        door: C(0xb5281f),
    },
    parts: &[
        Part::new([0.5, 2.6, 12.7, 17.1], 3.1, 0.35, Crown::Wide(5.8)),
        Part::new([7.86, 18.41, 10.7, 21.25], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(17.1),
            &[
                hole(Kind::Glazed, &[8.12], 0.45, [0.0, 2.1]),
                sash(&[2.02, 5.07, 11.17], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[4.05, 6.95, 9.85, 12.75, 15.65], 0.46, [0.65, 2.55]),
                sash(&[9.85], 0.36, [3.45, 4.55]),
            ],
        ),
        (
            On::Right(12.7),
            &[
                sash(&[4.05, 6.95, 9.85, 12.75, 15.65], 0.46, [0.65, 2.55]),
                sash(&[9.85], 0.36, [3.45, 4.55]),
            ],
        ),
        (
            On::Front(18.41),
            &[hole(Kind::Garage, &[9.28], 1.1699999999999995, [-1.91, 0.24])],
        ),
        (
            On::Front(2.6),
            &[sash(&[2.0, 4.0, 9.2, 11.2], 0.5, [0.3, 2.4]).panes([2, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.0, 12.7, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.09),
            posts: &[
                [0.8, 0.3],
                [3.7, 0.3],
                [5.55, 0.3],
                [7.65, 0.3],
                [9.5, 0.3],
                [12.4, 0.3],
                [0.8, 2.5],
                [12.4, 2.5],
            ],
            rails: &[
                &[[1.0, 0.3], [3.5, 0.3]],
                &[[3.9, 0.3], [5.35, 0.3]],
                &[[7.85, 0.3], [9.3, 0.3]],
                &[[9.7, 0.3], [12.2, 0.3]],
                &[[0.8, 0.5], [0.8, 2.3]],
                &[[12.4, 0.5], [12.4, 2.3]],
            ],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.33, 17.1, 8.93, 18.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.12, 18.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.2, 6.4],
            half: [0.5, 0.4],
            top: 7.2,
            ink: C(0xa8492f),
        },
        Stack {
            at: [9.8, 6.4],
            half: [0.5, 0.4],
            top: 7.2,
            ink: C(0xa8492f),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.5], [6.6, -11.65]], 1.8)],
        shrubs: &[
            ([1.8, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([3.2, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([4.4, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([9.0, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([10.4, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([11.8, -0.8], 0.7, 0.9, Mat::DarkLeaf),
            ([2.2, -2.3], 0.9, 1.1, Mat::DarkLeaf),
            ([3.9, -2.3], 0.9, 1.1, Mat::DarkLeaf),
            ([9.4, -2.3], 0.8, 1.0, Mat::DarkLeaf),
            ([10.8, -2.3], 0.8, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-634.0, 306.5, 3.0, 15.2],
            [-631.5, 310.5, 7.0, 16.5],
            [-636.5, 310.5, 5.4, 14.9],
            [-633.0, 315.0, 3.5, 14.2],
            [-620.5, 317.0, 5.5, 13.5],
            [-638.5, 315.0, 3.0, 13.4],
            [-623.5, 332.0, 7.0, 9.7],
            [-641.5, 306.5, 2.5, 9.7],
        ],
        lot: &[[-644.6, 279.9], [-656.2, 287.1], [-627.0, 334.3], [-613.2, 327.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
