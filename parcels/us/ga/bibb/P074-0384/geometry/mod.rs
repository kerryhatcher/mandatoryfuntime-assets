//! 1191 Adams St: a white house of 1875 on the grass bank of its corner, with a pale metal roof, a porch round its side on pairs of slim columns, a porch upstairs under a pediment and a tall red chimney.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0384"],
    address: "1191 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, both porches, columns, rails, doors, windows, dormer, chimneys, base, steps, bank and shrubs",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only",
        },
        Evidence {
            what: "The back and the north side",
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
    also: &[Vec2::new(-1318.8, 1394.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1295.1, 1400.4));

pub static HOME: Home = Home {
    at: [-1285.91, 1408.05, -91.2],
    floor: 33.35,
    coat: Coat {
        wall: C(0xf1f0eb),
        boards: Some(0.14),
        base: C(0x8c3b30),
        trim: C(0xf6f5f1),
        shutter: C(0x2a302e),
        roof: C(0xd2d5d6),
        door: C(0xa12c2c),
    },
    parts: &[
        Part::new([1.9, 3.8, 14.4, 18.1], 7.4, 0.35, Crown::Hip(11.8)),
        Part::new([14.4, 9.2, 16.0, 18.1], 6.6, 0.35, Crown::Shed(On::Right(0.0), 7.8)),
        Part::new([11.23, 28.09, 18.12, 38.07], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([3.6, 4.6, 5.6, 9.0], 8.9, 0.2, Crown::Deep(10.2)).on(7.6),
    ],
    walls: &[
        (On::Front(3.8), &[hole(Kind::Glazed, &[8.7], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.1),
            &[
                hole(Kind::Glazed, &[9.71], 0.45, [0.0, 2.1]),
                sash(&[3.46, 6.59, 12.84], 0.46, [0.65, 2.75]),
                sash(&[3.46, 6.59, 9.71, 12.84], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Left(1.9),
            &[
                sash(&[5.23, 8.09, 10.95, 13.81, 16.67], 0.46, [0.65, 2.75]),
                sash(&[10.68, 13.65, 16.62], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Right(14.4),
            &[
                sash(&[5.1, 7.7], 0.46, [0.65, 2.75]),
                sash(&[5.1, 7.7], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Front(9.2),
            &[sash(&[15.2], 0.46, [0.65, 2.55]), sash(&[15.2], 0.46, [4.05, 5.8])],
        ),
        (
            On::Back(18.1),
            &[sash(&[15.2], 0.46, [0.65, 2.55]), sash(&[15.2], 0.46, [4.05, 5.8])],
        ),
        (
            On::Right(16.0),
            &[
                sash(&[10.68, 13.65, 16.62], 0.46, [0.65, 2.55]),
                sash(&[10.68, 13.65, 16.62], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Front(28.09),
            &[
                hole(Kind::Garage, &[12.95], 1.25, [-1.06, 1.09]),
                hole(Kind::Garage, &[16.4], 1.25, [-1.06, 1.09]),
            ],
        ),
        (
            On::Front(3.8),
            &[
                sash(&[3.4, 5.8, 11.8], 0.45, [0.35, 2.6]),
                sash(&[3.4, 5.6, 12.6], 0.45, [4.3, 6.3]),
                hole(Kind::Glazed, &[9.2], 0.45, [4.12, 6.2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 14.4, 3.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.1, 0.9),
            posts: &[
                [0.3, 0.3],
                [3.06, 0.3],
                [5.82, 0.3],
                [7.65, 0.3],
                [9.75, 0.3],
                [11.34, 0.3],
                [14.1, 0.3],
                [0.3, 3.7],
                [14.1, 3.7],
            ],
            rails: &[
                &[[0.5, 0.3], [2.86, 0.3]],
                &[[3.26, 0.3], [5.62, 0.3]],
                &[[6.02, 0.3], [7.45, 0.3]],
                &[[9.95, 0.3], [11.14, 0.3]],
                &[[11.54, 0.3], [13.9, 0.3]],
                &[[0.3, 0.5], [0.3, 3.5]],
                &[[14.1, 0.5], [14.1, 3.5]],
            ],
            steps: &[([8.7, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 3.8, 1.9, 9.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.1, 0.9),
            posts: &[[0.3, 4.1], [0.3, 6.6], [0.3, 9.1], [1.6, 8.9]],
            rails: &[
                &[[0.3, 4.3], [0.3, 6.4]],
                &[[0.3, 6.8], [0.3, 8.9]],
                &[[0.5, 8.9], [1.4, 8.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.91, 18.1, 10.51, 19.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.71, 19.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.3, 1.5, 11.1, 3.8],
            y: [4.05, 6.7],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Deep(9.0),
            post: Post::Doric(0.13),
            posts: &[[7.6, 1.8], [10.8, 1.8]],
            rails: &[
                &[[7.8, 1.8], [10.6, 1.8]],
                &[[7.6, 2.0], [7.6, 3.7]],
                &[[10.8, 2.0], [10.8, 3.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.75, 10.4],
            half: [0.5, 0.4],
            top: 13.4,
            ink: C(0x9a3f32),
        },
        Stack {
            at: [12.4, 12.2],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x9a3f32),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.7, -1.5], [8.7, -16.4]], 1.4)],
        trees: &[
            [-1314.5, 1407.5, 5.0, 17.0],
            [-1315.5, 1401.5, 4.0, 16.9],
            [-1313.5, 1395.0, 2.0, 7.4],
        ],
        lot: &[
            [-1277.6, 1391.6],
            [-1324.4, 1391.5],
            [-1324.4, 1401.6],
            [-1324.1, 1410.2],
            [-1277.4, 1409.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
