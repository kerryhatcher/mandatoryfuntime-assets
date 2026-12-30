//! 961 Park Place: a cream-white four-square house with a hipped roof, a dormer of three small windows, two pairs of shuttered windows and a wide porch on square columns in pairs on brick piers.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0037"],
    address: "961 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, dormer, chimney, windows, shutters, porch, columns, rail, wooden door, steps, flag, walk, shrubs, red maple, crape myrtles",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Long grey roof, white flat parts, white porch roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-622.9, 1071.5));

pub static HOME: Home = Home {
    at: [-608.25, 1074.26, -103.1],
    floor: 38.62,
    coat: Coat {
        wall: C(0xf0ede2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf9f8f4),
        shutter: C(0x9aa39b),
        roof: C(0x7f8386),
        door: C(0x6b4228),
    },
    parts: &[
        Part::new([0.8, 4.2, 10.4, 22.4], 7.4, 0.35, Crown::Hip(10.6)),
        Part::new([1.0, 22.4, 12.3, 25.9], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([3.8, 5.0, 7.4, 9.0], 9.4, 0.35, Crown::Hip(10.5)).on(8.0),
    ],
    walls: &[
        (On::Front(4.2), &[hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(22.4),
            &[sash(&[2.4, 5.6, 8.8], 0.46, [4.45, 6.4]).panes([1, 1])],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[5.72, 8.75, 11.78, 14.82, 17.85, 20.88], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.72, 8.75, 11.78, 14.82, 17.85, 20.88], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Right(10.4),
            &[
                sash(&[5.72, 8.75, 11.78, 14.82, 17.85, 20.88], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.72, 8.75, 11.78, 14.82, 17.85, 20.88], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Front(22.4),
            &[sash(&[11.35], 0.46, [0.65, 2.75]).panes([1, 1]).shutters()],
        ),
        (
            On::Back(25.9),
            &[
                hole(Kind::Glazed, &[8.06], 0.45, [0.0, 2.1]),
                sash(&[2.41, 5.24, 10.89], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (On::Left(1.0), &[sash(&[24.15], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(12.3), &[sash(&[24.15], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Front(4.2),
            &[
                sash(&[2.6, 8.6], 0.7, [0.5, 2.4]),
                sash(&[2.5, 3.5, 7.7, 8.7], 0.4, [4.4, 6.1]),
            ],
        ),
        (
            On::Front(5.0),
            &[sash(&[4.7, 5.6, 6.5], 0.32, [8.5, 9.2]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.8, 12.9, 4.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.15, 0.9),
            posts: &[
                [0.8, 1.1],
                [3.75, 1.1],
                [6.7, 1.1],
                [9.65, 1.1],
                [12.6, 1.1],
                [0.8, 4.1],
                [12.6, 4.1],
            ],
            rails: &[
                &[[1.0, 1.1], [3.55, 1.1]],
                &[[6.9, 1.1], [9.45, 1.1]],
                &[[9.85, 1.1], [12.4, 1.1]],
                &[[0.8, 1.3], [0.8, 3.9]],
                &[[12.6, 1.3], [12.6, 3.9]],
            ],
            steps: &[([5.6, 0.8], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.26, 25.9, 8.86, 27.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.06, 27.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.4, 9.6],
        half: [0.5, 0.4],
        top: 12.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -0.7], [5.6, -4.6]], 1.8)],
        shrubs: &[
            ([1.4, -0.6], 0.7, 0.9, Mat::DarkLeaf),
            ([2.8, -0.6], 0.7, 0.9, Mat::DarkLeaf),
            ([8.4, -0.6], 0.7, 0.9, Mat::DarkLeaf),
            ([9.8, -0.6], 0.7, 0.9, Mat::DarkLeaf),
            ([11.2, -0.6], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-641.5, 1082.5, 4.0, 25.0],
            [-645.0, 1074.0, 5.5, 23.1],
            [-655.5, 1084.5, 7.0, 21.6],
            [-647.5, 1086.5, 3.5, 18.7],
            [-636.5, 1077.5, 2.5, 18.7],
            [-629.5, 1083.0, 7.0, 16.7],
        ],
        lot: &[[-608.6, 1061.3], [-669.1, 1080.5], [-666.7, 1094.8], [-605.3, 1076.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
