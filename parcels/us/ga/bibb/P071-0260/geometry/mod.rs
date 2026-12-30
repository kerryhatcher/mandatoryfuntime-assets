//! 114 Buford Place: a long house of 1916 by Neel Reid with walls of a warm pink-buff, a red-brown roof, blue-green shutters and, toward Vineville Avenue, a porch of two storeys on tall white columns.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0260"],
    address: "114 Buford Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, porch with its columns, round window, balustrade, shutters, doors with pediments, garden with crossed walks, sundial, brick-edged beds, stepping stones, seats, clipped hedge",
            known: Known::Seen,
            from: "Photos in a county packet of 2023, looked at only",
        },
        Evidence {
            what: "Red-brown roof with its small gables, chimneys, drive, outbuilding",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Architect and year",
            known: Known::Seen,
            from: "County packet of 2023",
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
    also: &[Vec2::new(-2971.2, 903.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2951.6, 912.6));

pub static HOME: Home = Home {
    at: [-2937.47, 918.41, -130.5],
    floor: 47.73,
    coat: Coat {
        wall: C(0xdcb49c),
        boards: None,
        base: C(0xb99a86),
        trim: C(0xf6f3ec),
        shutter: C(0x5f8583),
        roof: C(0x8a5a48),
        door: C(0x6b4a34),
    },
    parts: &[
        Part::new([2.8, 0.3, 24.1, 7.0], 6.6, 0.35, Crown::Wide(9.4)),
        Part::new([8.8, 7.0, 19.4, 13.4], 6.6, 0.35, Crown::Deep(9.4)),
        Part::new([10.9, 13.4, 17.6, 16.3], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([29.42, 12.89, 38.21, 19.46], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([9.4, 0.1, 14.0, 4.0], 6.6, 0.35, Crown::Deep(8.6)).on(6.3),
    ],
    walls: &[
        (
            On::Front(0.3),
            &[
                hole(Kind::Glazed, &[13.0], 0.48, [0.0, 2.15]),
                sash(&[4.32, 7.36, 10.41, 16.49, 19.54, 22.58], 0.46, [0.65, 2.55])
                    .panes([3, 2])
                    .shutters(),
                sash(&[4.32, 7.36, 10.41, 13.45, 16.49, 19.54, 22.58], 0.46, [4.05, 5.8])
                    .panes([3, 2])
                    .shutters(),
            ],
        ),
        (
            On::Back(7.0),
            &[
                sash(&[4.25, 7.15, 20.57, 22.92], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.25, 7.15, 20.57, 22.92], 0.46, [4.05, 5.8]).panes([3, 2]),
            ],
        ),
        (On::Left(2.8), &[sash(&[3.65], 0.36, [6.95, 8.05]).panes([3, 2])]),
        (
            On::Right(24.1),
            &[
                sash(&[1.98, 5.33], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.98, 5.33], 0.46, [4.05, 5.8]).panes([3, 2]),
                sash(&[3.65], 0.36, [6.95, 8.05]).panes([3, 2]),
            ],
        ),
        (On::Front(7.0), &[sash(&[14.1], 0.36, [6.95, 8.05]).panes([3, 2])]),
        (
            On::Back(13.4),
            &[
                sash(&[9.8, 18.5], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[10.57, 14.1, 17.63], 0.46, [4.05, 5.8]).panes([3, 2]),
                sash(&[14.1], 0.36, [6.95, 8.05]).panes([3, 2]),
            ],
        ),
        (
            On::Left(8.8),
            &[
                sash(&[8.6, 11.8], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[8.6, 11.8], 0.46, [4.05, 5.8]).panes([3, 2]),
            ],
        ),
        (
            On::Right(19.4),
            &[
                sash(&[8.6, 11.8], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[8.6, 11.8], 0.46, [4.05, 5.8]).panes([3, 2]),
            ],
        ),
        (
            On::Back(16.3),
            &[
                hole(Kind::Glazed, &[15.93], 0.45, [0.0, 2.1]),
                sash(&[12.58], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (On::Left(10.9), &[sash(&[14.85], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Right(17.6), &[sash(&[14.85], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Front(12.89),
            &[
                hole(Kind::Garage, &[31.62], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[36.01], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Left(2.8),
            &[
                hole(Kind::Glazed, &[3.7], 0.5, [0.0, 2.2]),
                sash(&[1.6, 5.8], 0.48, [0.5, 2.6]).panes([3, 2]),
                hole(Kind::Glazed, &[3.7], 0.5, [3.45, 5.6]),
                sash(&[1.6, 5.8], 0.48, [4.0, 5.8]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.2, -0.8, 13.8, 0.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.0, -0.8], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [15.12, 16.3, 16.73, 17.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([15.93, 17.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.4, 0.4, 2.8, 6.9],
            y: [-0.06, 6.1],
            beam: 0.5,
            over: 0.3,
            roof: Crown::Wide(9.2),
            post: Post::Doric(0.24),
            posts: &[[-0.1, 0.8], [-0.1, 2.7], [-0.1, 4.6], [-0.1, 6.5]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 0.6, 2.8, 6.7],
            y: [3.3, 3.4],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[&[[2.7, 0.7], [0.3, 0.7], [0.3, 6.6], [2.7, 6.6]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [8.6, 5.6],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0xa4543c),
        },
        Stack {
            at: [14.2, 10.0],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0xa4543c),
        },
    ],
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[13.0, -1.2], [13.0, -6.35]], 1.6),
            (Mat::Stone, &[[-9.6, 2.4], [-2.8, 9.2]], 1.0),
            (Mat::Stone, &[[-9.6, 9.2], [-2.8, 2.4]], 1.0),
            (Mat::Concrete, &[[12.4, -0.6], [12.4, -5.2]], 4.2),
        ],
        shrubs: &[
            ([-11.2, -3.2], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, -1.6], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 0.0], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 1.6], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 3.2], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 4.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 6.4], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 8.0], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 9.6], 0.6, 0.9, Mat::DarkLeaf),
            ([-11.2, 11.2], 0.6, 0.9, Mat::DarkLeaf),
            ([-10.0, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-8.4, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-6.8, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-5.2, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-3.6, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-2.0, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([-0.4, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([1.2, -3.8], 0.6, 0.9, Mat::DarkLeaf),
            ([5.0, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([6.6, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([8.2, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([17.0, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([18.8, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([20.6, -0.7], 0.6, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-2954.5, 925.0, 2.5, 14.7],
            [-2961.5, 920.0, 2.5, 11.4],
            [-2948.0, 932.0, 7.0, 7.7],
            [-2960.0, 892.0, 3.0, 7.0],
            [-2967.5, 907.0, 2.0, 5.8],
            [-2965.5, 896.5, 3.0, 3.9],
            [-2962.0, 906.0, 3.5, 3.9],
            [-2962.0, 910.0, 2.5, 3.9],
            [-2947.0, 921.5, 2.5, 3.3],
        ],
        lot: &[[-2928.3, 923.0], [-2959.7, 885.2], [-2979.6, 902.3], [-2947.9, 938.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
