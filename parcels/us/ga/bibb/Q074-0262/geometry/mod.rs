//! 1055 Magnolia Street: a gray-green Craftsman house with grouped porch posts, brick steps and a hipped dormer.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0262"],
    address: "1055 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Porch, brick steps and rails",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Gray-green siding, paired columns, tall left chimney and dormer",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Rear roof vent",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-744.2, 300.6));

pub static HOME: Home = Home {
    at: [-743.48, 311.26, -32.2],
    floor: 19.32,
    coat: Coat {
        wall: C(0x89968b),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 3.45, 9.2, 17.6], 5.85, 0.35, Crown::Hip(8.4)),
        Part::new([3.4, 4.4, 6.2, 8.0], 7.2, 0.24, Crown::Hip(7.95)).on(6.0),
    ],
    lumps: &[([3.28, 13.58, 3.52, 13.82], 5.8, 8.3, C(0x666965))],
    walls: &[
        (
            On::Front(3.45),
            &[
                sash(&[2.03, 4.92, 7.77], 0.46, [4.05, 5.4]).panes([3, 1]),
                hole(Kind::Glazed, &[5.8], 0.48, [0.0, 2.15]),
                sash(&[2.03, 7.77], 0.46, [0.65, 2.52]).panes([3, 1]),
            ],
        ),
        (
            On::Back(17.6),
            &[
                hole(Kind::Glazed, &[4.9], 0.45, [0.0, 2.1]),
                sash(&[2.03, 7.77], 0.46, [0.65, 2.52]).panes([3, 1]),
                sash(&[2.03, 4.9, 7.77], 0.46, [3.67, 5.4]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[4.87, 7.7, 10.53, 13.36, 16.19], 0.46, [0.65, 2.52]).panes([3, 1]),
                sash(&[4.87, 7.7, 10.53, 13.36, 16.19], 0.46, [3.67, 5.4]).panes([3, 1]),
            ],
        ),
        (
            On::Right(9.2),
            &[
                sash(&[4.87, 7.7, 10.53, 13.36, 16.19], 0.46, [0.65, 2.52]).panes([3, 1]),
                sash(&[4.87, 7.7, 10.53, 13.36, 16.19], 0.46, [3.67, 5.4]).panes([3, 1]),
            ],
        ),
        (On::Front(4.4), &[sash(&[4.3, 5.3], 0.35, [6.35, 7.05]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.0, 9.2, 3.45],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[
                [0.9, 0.3],
                [3.57, 0.3],
                [4.75, 0.3],
                [6.85, 0.3],
                [8.9, 0.3],
                [0.9, 3.35],
                [8.9, 3.35],
            ],
            rails: &[
                &[[1.1, 0.3], [3.37, 0.3]],
                &[[3.77, 0.3], [4.55, 0.3]],
                &[[7.05, 0.3], [8.7, 0.3]],
                &[[0.9, 0.5], [0.9, 3.15]],
                &[[8.9, 0.5], [8.9, 3.15]],
            ],
            steps: &[([5.8, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.1, 17.6, 5.7, 18.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.9, 18.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [0.65, 11.2],
        half: [0.5, 0.4],
        top: 8.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.8, -1.5], [5.8, -4.15]], 1.4)],
        shrubs: &[
            ([1.0, -0.7], 0.6, 0.8, Mat::DarkLeaf),
            ([8.0, -0.8], 0.8, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-753.5, 285.5, 6.0, 13.2]],
        lot: &[
            [-753.3, 278.9],
            [-760.5, 283.4],
            [-744.1, 310.4],
            [-735.1, 305.1],
            [-736.4, 302.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
