//! 876 Mulberry St: an apartment house of 1925 in red brick, tall and narrow, with a point over the middle of its front, white windows and a porch on ten round columns with a white balustrade.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0203"],
    address: "876 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, pale stone of the ground storey, windows, point over the front, porch, columns, balustrade, back with its iron stairs",
            known: Known::Seen,
            from: "Photos of 2023 and 1987 in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "Size of the porch, 7.2 by 3.2 m and 3.5 m high",
            known: Known::Seen,
            from: "Sizes written on a photo in the same papers",
        },
        Evidence {
            what: "The white lean-to behind is left out, as it was to be pulled down in 2023",
            known: Known::Seen,
            from: "The same papers",
        },
        Evidence {
            what: "Flats are inside; no plan was found, so the insides are left out",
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

crate::home_detail!(Vec2::new(-457.9, 19.7));

pub static HOME: Home = Home {
    at: [-450.00, 2.46, -179.9],
    floor: 14.84,
    coat: Coat {
        wall: C(0x8f4634),
        boards: None,
        base: C(0xcfc8b8),
        trim: C(0xf1efe8),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c4),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.5, 17.0, 9.9], 16.4, 0.12, Crown::Flat(0.0)),
        Part::new([2.0, 9.9, 15.9, 23.0], 16.38, 0.12, Crown::Flat(0.0)),
        Part::new([0.5, 23.0, 16.5, 33.8], 16.36, 0.12, Crown::Flat(0.0)),
        Part::new([5.0, 0.44, 11.8, 4.0], 16.4, 0.25, Crown::Deep(18.3)).on(16.0),
    ],
    walls: &[
        (
            On::Front(0.5),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[1.7, 5.1, 11.9, 15.3], 0.46, [0.65, 2.55]),
                sash(&[2.3, 13.25, 15.75], 0.46, [4.06, 5.81]),
                sash(&[1.7, 5.1, 8.5, 11.9, 15.3], 0.46, [7.32, 9.07]),
                sash(&[1.7, 5.1, 8.5, 11.9, 15.3], 0.46, [10.58, 12.33]),
                sash(&[1.7, 5.1, 8.5, 11.9, 15.3], 0.46, [13.84, 15.59]),
            ],
        ),
        (
            On::Back(9.9),
            &[
                sash(&[0.9], 0.46, [0.65, 2.55]),
                sash(&[0.9], 0.46, [4.06, 5.81]),
                sash(&[0.9], 0.46, [7.32, 9.07]),
                sash(&[0.9], 0.46, [10.58, 12.33]),
                sash(&[0.9], 0.46, [13.84, 15.59]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[2.07, 5.2, 8.33], 0.46, [0.65, 2.55]),
                sash(&[2.07, 5.2, 8.33], 0.46, [4.06, 5.81]),
                sash(&[2.07, 5.2, 8.33], 0.46, [7.32, 9.07]),
                sash(&[2.07, 5.2, 8.33], 0.46, [10.58, 12.33]),
                sash(&[2.07, 5.2, 8.33], 0.46, [13.84, 15.59]),
            ],
        ),
        (
            On::Right(17.0),
            &[
                sash(&[2.07, 5.2, 8.33], 0.46, [0.65, 2.55]),
                sash(&[2.07, 5.2, 8.33], 0.46, [4.06, 5.81]),
                sash(&[2.07, 5.2, 8.33], 0.46, [7.32, 9.07]),
                sash(&[2.07, 5.2, 8.33], 0.46, [10.58, 12.33]),
                sash(&[2.07, 5.2, 8.33], 0.46, [13.84, 15.59]),
            ],
        ),
        (
            On::Left(2.0),
            &[
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [0.65, 2.55]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [4.06, 5.81]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [7.31, 9.06]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [10.57, 12.32]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [13.82, 15.57]),
            ],
        ),
        (
            On::Right(15.9),
            &[
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [0.65, 2.55]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [4.06, 5.81]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [7.31, 9.06]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [10.57, 12.32]),
                sash(&[11.54, 14.81, 18.09, 21.36], 0.46, [13.82, 15.57]),
            ],
        ),
        (
            On::Front(23.0),
            &[
                sash(&[1.2], 0.46, [0.65, 2.55]),
                sash(&[1.2], 0.46, [4.05, 5.8]),
                sash(&[1.2], 0.46, [7.3, 9.05]),
                sash(&[1.2], 0.46, [10.56, 12.31]),
                sash(&[1.2], 0.46, [13.81, 15.56]),
            ],
        ),
        (
            On::Back(33.8),
            &[
                hole(Kind::Glazed, &[8.5], 0.45, [0.0, 2.1]),
                sash(&[2.1, 5.3, 11.7, 14.9], 0.46, [0.65, 2.55]),
                sash(&[2.1, 5.3, 8.5, 11.7, 14.9], 0.46, [4.05, 5.8]),
                sash(&[2.1, 5.3, 8.5, 11.7, 14.9], 0.46, [7.3, 9.05]),
                sash(&[2.1, 5.3, 8.5, 11.7, 14.9], 0.46, [10.56, 12.31]),
                sash(&[2.1, 5.3, 8.5, 11.7, 14.9], 0.46, [13.81, 15.56]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[24.8, 28.4, 32.0], 0.46, [0.65, 2.55]),
                sash(&[24.8, 28.4, 32.0], 0.46, [4.05, 5.8]),
                sash(&[24.8, 28.4, 32.0], 0.46, [7.3, 9.05]),
                sash(&[24.8, 28.4, 32.0], 0.46, [10.56, 12.31]),
                sash(&[24.8, 28.4, 32.0], 0.46, [13.81, 15.56]),
            ],
        ),
        (
            On::Right(16.5),
            &[
                sash(&[24.8, 28.4, 32.0], 0.46, [0.65, 2.55]),
                sash(&[24.8, 28.4, 32.0], 0.46, [4.05, 5.8]),
                sash(&[24.8, 28.4, 32.0], 0.46, [7.3, 9.05]),
                sash(&[24.8, 28.4, 32.0], 0.46, [10.56, 12.31]),
                sash(&[24.8, 28.4, 32.0], 0.46, [13.81, 15.56]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.8, -2.7, 12.0, 0.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [5.1, -2.4],
                [7.35, -2.4],
                [9.45, -2.4],
                [11.7, -2.4],
                [5.1, 0.4],
                [11.7, 0.4],
            ],
            crest: &[&[[4.95, 0.4], [4.95, -2.55], [11.85, -2.55], [11.85, 0.4]]],
            steps: &[([8.4, -2.7], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.7, 33.8, 9.3, 34.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.5, 34.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[8.4, -4.2], [8.4, -7.6]], 1.8)],
        shrubs: &[
            ([3.6, -0.9], 0.7, 1.4, Mat::DarkLeaf),
            ([13.2, -0.9], 0.9, 1.6, Mat::DarkLeaf),
            ([14.6, -0.9], 0.9, 1.6, Mat::DarkLeaf),
            ([2.2, -0.9], 0.7, 1.4, Mat::DarkLeaf),
        ],
        trees: &[
            [-491.0, 42.5, 3.0, 5.8],
            [-482.0, 42.5, 2.5, 5.2],
            [-497.0, 42.0, 2.5, 4.9],
            [-449.5, 37.0, 2.0, 4.4],
        ],
        lot: &[
            [-450.5, -3.6],
            [-469.8, -3.5],
            [-469.3, 16.5],
            [-468.4, 39.5],
            [-498.3, 39.6],
            [-498.0, 62.0],
            [-449.0, 61.6],
            [-449.5, 31.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
