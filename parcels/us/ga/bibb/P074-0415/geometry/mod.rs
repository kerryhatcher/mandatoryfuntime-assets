//! 1638 Rembert Avenue: a sage-green house of 1890 with dark green trim, a gabled part of two storeys at its right, a dormer in the long slope at its left, a tall red chimney and a porch with red brackets.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0415"],
    address: "1638 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, gable, dormer, chimney, porch, its small gable, turned posts with red brackets, dark red door, brick steps, clipped hedge with a gap for the walk",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Grey roofs, steps in them at the back, pergola",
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

crate::home_detail!(Vec2::new(-1417.8, 1348.7));

pub static HOME: Home = Home {
    at: [-1411.76, 1338.72, 179.2],
    floor: 29.77,
    coat: Coat {
        wall: C(0xa9b8a4),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0x35503f),
        shutter: C(0x2a302e),
        roof: C(0x5f6468),
        door: C(0x6b2320),
    },
    parts: &[
        Part::new([0.3, 2.6, 7.2, 13.8], 4.4, 0.35, Crown::Shed(On::Left(0.0), 8.0)),
        Part::new([7.2, 2.6, 12.4, 13.8], 6.6, 0.35, Crown::Deep(9.6)).brackets(),
        Part::new([2.3, 13.8, 12.4, 16.6], 4.4, 0.35, Crown::Shed(On::Front(0.0), 6.0)),
        Part::new([5.5, 16.6, 11.9, 21.7], 2.7, 0.35, Crown::Shed(On::Front(0.0), 4.4)),
        Part::new([2.6, 4.4, 4.6, 7.4], 6.7, 0.2, Crown::Deep(7.5)).on(4.6),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (On::Back(13.8), &[sash(&[1.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.3),
            &[sash(&[4.0, 6.8, 9.6, 12.4], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(2.6), &[sash(&[9.8], 0.36, [6.95, 8.05]).panes([1, 1])]),
        (On::Back(13.8), &[sash(&[9.8], 0.36, [6.95, 8.05]).panes([1, 1])]),
        (
            On::Right(12.4),
            &[
                sash(&[4.0, 6.8, 9.6, 12.4], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.0, 6.8, 9.6, 12.4], 0.46, [4.05, 5.8]).panes([1, 1]),
            ],
        ),
        (On::Back(16.6), &[sash(&[3.8], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(2.3), &[sash(&[15.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(12.4), &[sash(&[15.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(21.7),
            &[
                hole(Kind::Glazed, &[10.3], 0.45, [0.0, 2.1]),
                sash(&[7.1], 0.46, [0.65, 2.35]).panes([1, 1]),
            ],
        ),
        (
            On::Left(5.5),
            &[sash(&[17.88, 20.43], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Right(11.9),
            &[sash(&[17.88, 20.43], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Front(2.6),
            &[
                sash(&[2.4, 4.4], 0.46, [0.3, 2.5]),
                sash(&[8.4, 10.6], 0.46, [0.3, 2.5]),
                sash(&[8.7, 10.6], 0.42, [4.4, 6.0]),
            ],
        ),
        (On::Front(4.4), &[sash(&[3.2, 4.0], 0.32, [5.7, 6.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.2, 9.6, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Turned(0.1),
            posts: &[
                [0.6, 0.5],
                [3.5, 0.5],
                [5.15, 0.5],
                [7.25, 0.5],
                [9.3, 0.5],
                [0.6, 2.5],
                [9.3, 2.5],
            ],
            rails: &[
                &[[0.8, 0.5], [3.3, 0.5]],
                &[[3.7, 0.5], [4.95, 0.5]],
                &[[7.45, 0.5], [9.1, 0.5]],
                &[[0.6, 0.7], [0.6, 2.3]],
                &[[9.3, 0.7], [9.3, 2.3]],
            ],
            steps: &[([6.2, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.5, 21.7, 11.1, 22.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.3, 22.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.8, 8.4],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0xa4543c),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.2, -1.3], [6.2, -5.7]], 1.5)],
        shrubs: &[
            ([0.4, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([1.6, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([2.8, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([7.6, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([8.8, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([10.0, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([11.2, -5.4], 0.6, 1.1, Mat::DarkLeaf),
            ([1.2, -1.0], 0.8, 1.1, Mat::DarkLeaf),
            ([3.0, -1.0], 0.8, 1.0, Mat::DarkLeaf),
            ([9.4, -1.2], 0.8, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-1424.0, 1367.0, 7.0, 17.4],
            [-1415.0, 1367.0, 5.0, 16.6],
            [-1410.5, 1365.0, 7.0, 15.2],
            [-1407.0, 1358.5, 2.5, 8.7],
        ],
        lot: &[
            [-1405.5, 1332.5],
            [-1428.5, 1332.8],
            [-1428.0, 1371.7],
            [-1406.0, 1371.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
