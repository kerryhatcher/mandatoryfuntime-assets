//! 1167 Bond Street: a cream house of 1900 with rust and green trim, a small gabled tower window with diamond panes, a porch with a wide pediment at its left, and an iron fence with a gate.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0165"],
    address: "1167 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, rust and green trim, gable, diamond panes, brick chimney, porch with its pediment, round column, dark door, bay with blinds, walk, hedge, iron fence, palm",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Grey roof of many gables with white flat edges, large deck at the front right",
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

crate::home_detail!(Vec2::new(-1010.7, -111.0));

pub static HOME: Home = Home {
    at: [-1015.16, -101.43, -17.3],
    floor: 33.91,
    coat: Coat {
        wall: C(0xe6dcc0),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf0ead6),
        shutter: C(0x2a302e),
        roof: C(0x7b8084),
        door: C(0x2c2320),
    },
    parts: &[
        Part::new([0.5, 2.6, 12.2, 14.2], 6.4, 0.35, Crown::Hip(10.0)),
        Part::new([8.2, -0.8, 12.2, 2.6], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([4.2, 14.2, 12.2, 17.1], 5.0, 0.35, Crown::Shed(On::Front(0.0), 6.4)),
        Part::new([4.0, 2.1, 5.8, 5.0], 6.3, 0.35, Crown::Deep(7.6))
            .on(4.0)
            .ink(C(0xc9694a)),
        Part::new([8.1, -0.9, 12.3, 6.0], 6.4, 0.35, Crown::Hip(8.6)).on(6.1),
        Part::new([0.1, -0.9, 5.2, 2.4], 3.3, 0.3, Crown::Deep(4.8))
            .on(3.0)
            .ink(C(0xd98a5c)),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.2),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[2.3], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[4.05, 6.95, 9.85, 12.75], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.05, 6.95, 9.85, 12.75], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.2),
            &[
                sash(&[4.05, 6.95, 9.85, 12.75], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.05, 6.95, 9.85, 12.75], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (On::Left(8.2), &[sash(&[0.9], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Right(12.2),
            &[
                sash(&[0.9], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[0.9], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.1),
            &[
                hole(Kind::Glazed, &[8.2], 0.45, [0.0, 2.1]),
                sash(&[5.53, 10.87], 0.42, [0.65, 2.1]).panes([1, 1]),
                sash(&[5.53, 8.2, 10.87], 0.42, [3.25, 4.55]).panes([1, 1]),
            ],
        ),
        (
            On::Left(4.2),
            &[
                sash(&[15.65], 0.42, [0.65, 2.1]).panes([1, 1]),
                sash(&[15.65], 0.42, [3.25, 4.55]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.2),
            &[
                sash(&[15.65], 0.42, [0.65, 2.1]).panes([1, 1]),
                sash(&[15.65], 0.42, [3.25, 4.55]).panes([1, 1]),
            ],
        ),
        (
            On::Front(2.6),
            &[sash(&[2.6], 0.6, [0.4, 2.5]), sash(&[6.8], 0.4, [4.4, 6.0])],
        ),
        (On::Front(2.1), &[sash(&[4.9], 0.42, [4.4, 5.5]).panes([5, 5])]),
        (
            On::Front(-0.8),
            &[
                sash(&[9.4, 11.0], 0.46, [0.5, 2.6]),
                sash(&[9.4, 11.0], 0.46, [4.3, 6.0]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.8, 8.2, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Doric(0.12),
            posts: &[
                [0.5, -0.5],
                [2.97, -0.5],
                [5.15, -0.5],
                [7.25, -0.5],
                [7.9, -0.5],
                [0.5, 2.5],
            ],
            rails: &[
                &[[0.7, -0.5], [2.77, -0.5]],
                &[[3.17, -0.5], [4.95, -0.5]],
                &[[0.5, -0.3], [0.5, 2.3]],
            ],
            steps: &[([6.2, -0.8], On::Front(0.0), 1.8, Mat::Cream)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.4, 17.1, 9.0, 18.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.2, 18.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.0, 6.7],
        half: [0.5, 0.4],
        top: 11.8,
        ink: C(0xa4543c),
    }],
    yard: Yard {
        shrubs: &[
            ([0.6, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([1.7, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([2.8, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([3.9, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([4.8, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([11.4, -2.2], 0.9, 1.2, Mat::DarkLeaf),
        ],
        lot: &[
            [-1006.6, -121.0],
            [-1020.0, -116.8],
            [-1014.4, -99.8],
            [-1001.2, -103.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
