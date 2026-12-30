//! 1071 Magnolia Street: a gray Craftsman house with paired porch posts on brick piers and three small windows in a low gable.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0260"],
    address: "1071 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray boards, piers, broad steps and porch",
            known: Known::Seen,
            from: "Photo of the county assessor of 2025",
        },
        Evidence {
            what: "Three narrow gable windows, brackets, transom, dark door and shrubs",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Wood privacy fence and walk",
            known: Known::Seen,
            from: "County planning packet of 2023, pages 3 and 10",
        },
        Evidence {
            what: "Unseen openings, exact spacing of posts, sizes of planting and roof fittings",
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

crate::home_detail!(Vec2::new(-762.8, 312.3));

pub static HOME: Home = Home {
    at: [-762.99, 322.87, -32.1],
    floor: 19.49,
    coat: Coat {
        wall: C(0x999fa1),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.27, 2.2, 10.2, 14.84], 6.8, 0.35, Crown::Hip(8.5)).brackets(),
        Part::new([2.0, 2.2, 9.6, 8.0], 6.8, 0.45, Crown::Deep(8.6))
            .on(6.6)
            .brackets(),
    ],
    lumps: &[([1.58, 10.58, 1.82, 10.82], 6.6, 7.36, C(0x666965))],
    walls: &[
        (
            On::Front(2.2),
            &[
                sash(&[2.76, 5.73, 8.71], 0.46, [4.05, 5.4]).panes([3, 1]),
                hole(Kind::Glazed, &[3.1], 0.48, [0.0, 2.15]),
                sash(&[5.73, 8.71], 0.46, [0.65, 2.55]).panes([3, 1]),
            ],
        ),
        (
            On::Back(14.84),
            &[
                hole(Kind::Glazed, &[5.73], 0.45, [0.0, 2.1]),
                sash(&[2.76, 8.71], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[2.76, 5.73, 8.71], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Left(1.27),
            &[
                sash(&[3.78, 6.94, 10.1, 13.26], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[3.78, 6.94, 10.1, 13.26], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Right(10.2),
            &[
                sash(&[3.78, 6.94, 10.1, 13.26], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[3.78, 6.94, 10.1, 13.26], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Front(2.2),
            &[sash(&[4.9, 5.8, 6.7], 0.33, [7.04, 7.82]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.27, 0.0, 10.0, 2.2],
            y: [-0.06, 2.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.14, 0.95),
            posts: &[
                [1.57, 0.3],
                [4.28, 0.3],
                [6.99, 0.3],
                [9.7, 0.3],
                [1.57, 2.1],
                [9.7, 2.1],
            ],
            rails: &[
                &[[4.48, 0.3], [6.79, 0.3]],
                &[[7.19, 0.3], [9.5, 0.3]],
                &[[1.57, 0.5], [1.57, 1.9]],
                &[[9.7, 0.5], [9.7, 1.9]],
            ],
            steps: &[([3.1, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.93, 14.84, 6.53, 15.94],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.73, 15.94], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.6, 8.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.6, 9.7],
            half: [0.5, 0.4],
            top: 9.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        fences: &[(&[[1.0, 2.8], [1.6, 30.7]], 1.8, Fence::Boards)],
        paths: &[(Mat::Concrete, &[[3.1, -1.5], [3.1, -4.4]], 1.9)],
        shrubs: &[
            ([1.6, -1.0], 0.45, 0.6, Mat::DarkLeaf),
            ([1.6, -2.2], 0.45, 0.6, Mat::DarkLeaf),
            ([4.6, -1.0], 0.45, 0.6, Mat::DarkLeaf),
            ([4.6, -2.2], 0.45, 0.6, Mat::DarkLeaf),
        ],
        trees: &[[-773.0, 301.0, 7.0, 21.4], [-771.5, 295.0, 7.0, 21.7]],
        lot: &[[-769.9, 289.1], [-779.5, 295.0], [-763.5, 321.8], [-753.2, 315.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
