//! 765 Cherry St: a large red brick house of 1931 with a portico of four tall white columns and a half-round drive, used as a mortuary, with a long flat building behind.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0192"],
    address: "765 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, portico with its pediment and fan window, columns, five bays of windows with black shutters, white double door, white canopy at the west, clipped hedge in a half round, name sign",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Half-round drive, white middle of the roof, round paved spot, long rear building",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-265.4, 93.4));

pub static HOME: Home = Home {
    at: [-281.22, 122.93, -1.2],
    floor: 5.93,
    coat: Coat {
        wall: C(0x8b4b3b),
        boards: None,
        base: C(0x7c4234),
        trim: C(0xf4f2ec),
        shutter: C(0x1c1f22),
        roof: C(0x4b5057),
        door: C(0xf4f2ec),
    },
    parts: &[
        Part::new(
            [5.65, 3.66, 25.4, 33.5],
            7.4,
            0.5,
            Crown::Deck([13.0, 12.0, 19.2, 28.6], 10.8),
        ),
        Part::new([0.0, 47.2, 32.3, 56.1], 7.6, 0.12, Crown::Flat(0.0)),
        Part::new([17.6, 33.5, 23.8, 47.2], 7.4, 0.12, Crown::Flat(0.0)),
        Part::new([6.5, 33.5, 17.6, 40.0], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([9.4, 0.0, 21.0, 6.0], 7.7, 0.35, Crown::Deep(9.9)).on(7.0),
    ],
    walls: &[
        (On::Front(3.66), &[hole(Kind::Glazed, &[15.5], 0.48, [0.0, 2.15])]),
        (
            On::Back(33.5),
            &[
                sash(&[24.62], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[7.12, 10.07, 13.02, 15.97, 24.62], 0.46, [4.45, 6.4]).panes([3, 2]),
            ],
        ),
        (
            On::Left(5.65),
            &[
                sash(
                    &[5.15, 8.14, 11.12, 14.1, 17.09, 20.07, 23.06, 26.04, 29.02, 32.01],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([3, 2]),
                sash(
                    &[5.15, 8.14, 11.12, 14.1, 17.09, 20.07, 23.06, 26.04, 29.02, 32.01],
                    0.46,
                    [4.45, 6.4],
                )
                .panes([3, 2]),
            ],
        ),
        (
            On::Right(25.4),
            &[
                sash(
                    &[5.15, 8.14, 11.12, 14.1, 17.09, 20.07, 23.06, 26.04, 29.02, 32.01],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([3, 2]),
                sash(
                    &[5.15, 8.14, 11.12, 14.1, 17.09, 20.07, 23.06, 26.04, 29.02, 32.01],
                    0.46,
                    [4.45, 6.4],
                )
                .panes([3, 2]),
            ],
        ),
        (
            On::Front(47.2),
            &[
                sash(
                    &[1.45, 4.35, 7.25, 10.15, 13.05, 15.95, 25.22, 28.05, 30.88],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([3, 2])
                .shutters(),
                sash(
                    &[1.45, 4.35, 7.25, 10.15, 13.05, 15.95, 25.22, 28.05, 30.88],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([3, 2])
                .shutters(),
            ],
        ),
        (
            On::Back(56.1),
            &[
                hole(Kind::Glazed, &[17.76], 0.45, [0.0, 2.1]),
                sash(
                    &[1.61, 4.84, 8.07, 11.3, 14.54, 20.99, 24.22, 27.45, 30.68],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([3, 2]),
                sash(
                    &[1.61, 4.84, 8.07, 11.3, 14.54, 17.76, 20.99, 24.22, 27.45, 30.68],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[48.68, 51.65, 54.62], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[48.68, 51.65, 54.62], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(32.3),
            &[
                sash(&[48.68, 51.65, 54.62], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[48.68, 51.65, 54.62], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(17.6),
            &[
                sash(&[41.73, 45.38], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[35.21, 38.64, 42.06, 45.49], 0.46, [4.45, 6.4]).panes([3, 2]),
            ],
        ),
        (
            On::Right(23.8),
            &[
                sash(&[35.21, 38.64, 42.06, 45.49], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[35.21, 38.64, 42.06, 45.49], 0.46, [4.45, 6.4]).panes([3, 2]),
            ],
        ),
        (
            On::Back(40.0),
            &[sash(&[7.89, 10.66, 13.44, 16.21], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Left(6.5),
            &[sash(&[35.12, 38.38], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(3.66),
            &[
                sash(&[7.6, 11.4, 19.6, 23.4], 0.5, [0.6, 2.6]).panes([3, 2]).shutters(),
                sash(&[7.6, 11.4, 15.5, 19.6, 23.4], 0.5, [4.4, 6.3])
                    .panes([3, 2])
                    .shutters(),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Arched(2), &[15.2], 0.6, [8.0, 8.1])]),
    ],
    porches: &[
        Porch {
            deck: [16.96, 56.1, 18.56, 57.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([17.76, 57.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.4, 0.0, 21.0, 3.66],
            y: [-0.06, 6.4],
            beam: 0.7,
            over: 0.2,
            roof: Crown::Bare,
            post: Post::Corinthian(0.33),
            posts: &[[9.9, 0.5], [13.3, 0.5], [17.1, 0.5], [20.5, 0.5]],
            steps: &[([15.2, 0.0], On::Front(0.0), 6.0, Mat::Concrete)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.15, 12.3, 5.65, 18.2],
            y: [-1.15, 2.9],
            beam: 0.5,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[2.5, 12.7], [2.5, 15.2], [2.5, 17.8]],
            floor: Mat::Asphalt,
            ..Porch::EMPTY
        },
        Porch {
            deck: [25.4, 12.0, 29.0, 17.7],
            y: [-0.9, 2.9],
            beam: 0.5,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[28.7, 12.4], [28.7, 17.3]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[
                    [22.13, -7.23],
                    [21.71, -5.62],
                    [20.91, -4.15],
                    [19.79, -2.92],
                    [18.41, -1.98],
                    [16.85, -1.4],
                    [15.2, -1.2],
                    [13.55, -1.4],
                    [11.99, -1.98],
                    [10.61, -2.92],
                    [9.49, -4.15],
                    [8.69, -5.62],
                    [8.27, -7.23],
                    [10.94, -7.6],
                    [11.2, -6.61],
                    [11.69, -5.71],
                    [12.38, -4.95],
                    [13.23, -4.38],
                    [14.18, -4.02],
                    [15.2, -3.9],
                    [16.22, -4.02],
                    [17.17, -4.38],
                    [18.02, -4.95],
                    [18.71, -5.71],
                    [19.2, -6.61],
                    [19.46, -7.6],
                ],
            ),
            (Mat::Asphalt, &[[0.2, -8.0], [4.6, -8.0], [4.6, 46.6], [0.2, 46.6]]),
            (Mat::Asphalt, &[[24.6, 34.2], [31.8, 34.2], [31.8, 46.6], [24.6, 46.6]]),
        ],
        shrubs: &[
            ([22.69, -4.99], 0.55, 0.8, Mat::DarkLeaf),
            ([22.0, -3.78], 0.55, 0.8, Mat::DarkLeaf),
            ([21.1, -2.71], 0.55, 0.8, Mat::DarkLeaf),
            ([20.02, -1.81], 0.55, 0.8, Mat::DarkLeaf),
            ([10.38, -1.81], 0.55, 0.8, Mat::DarkLeaf),
            ([9.3, -2.71], 0.55, 0.8, Mat::DarkLeaf),
            ([8.4, -3.78], 0.55, 0.8, Mat::DarkLeaf),
            ([7.71, -4.99], 0.55, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-263.5, 124.0, 2.0, 7.6],
            [-273.5, 127.0, 2.5, 5.0],
            [-256.5, 125.5, 2.5, 3.6],
        ],
        lot: &[
            [-249.1, 66.8],
            [-282.1, 67.0],
            [-280.9, 129.3],
            [-249.2, 130.6],
            [-248.8, 97.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
