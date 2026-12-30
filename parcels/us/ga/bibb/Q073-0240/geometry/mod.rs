//! 1214 Hardeman Ave: a deep house of about 1900 with a grey roof in many gables, two storeys tall, with steps between iron rails and a fence of dark red along its side.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0240"],
    address: "1214 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-964.7, 503.4));

pub static HOME: Home = Home {
    at: [-963.14, 488.46, 165.2],
    floor: 33.16,
    coat: Coat {
        wall: C(0xe5e0d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a7d80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 2.6, 9.5, 23.2], 6.4, 0.35, Crown::Hip(9.7)),
        Part::new([4.4, 2.54, 9.54, 9.0], 6.4, 0.35, Crown::Deep(9.2)).on(6.0),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[5.15, 8.05], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(23.2),
            &[
                hole(Kind::Glazed, &[5.15], 0.45, [0.0, 2.1]),
                sash(&[2.25, 8.05], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.25, 5.15, 8.05], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[4.07, 7.01, 9.96, 12.9, 15.84, 18.79, 21.73], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.07, 7.01, 9.96, 12.9, 15.84, 18.79, 21.73], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.5),
            &[
                sash(&[4.07, 7.01, 9.96, 12.9, 15.84, 18.79, 21.73], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.07, 7.01, 9.96, 12.9, 15.84, 18.79, 21.73], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.0, 9.5, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Square(0.12),
            posts: &[
                [1.1, 0.3],
                [1.95, 0.3],
                [4.05, 0.3],
                [6.5, 0.3],
                [9.2, 0.3],
                [1.1, 2.5],
                [9.2, 2.5],
            ],
            rails: &[
                &[[1.3, 0.3], [1.75, 0.3]],
                &[[4.25, 0.3], [6.3, 0.3]],
                &[[6.7, 0.3], [9.0, 0.3]],
                &[[1.1, 0.5], [1.1, 2.3]],
                &[[9.2, 0.5], [9.2, 2.3]],
            ],
            steps: &[([3.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.35, 23.2, 5.95, 24.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.15, 24.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.6, 18.4],
        half: [0.5, 0.4],
        top: 10.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -1.5], [3.0, -4.9]], 1.4)],
        fences: &[
            (&[[-1.4, -3.3], [-1.5, 2.8], [-2.0, 16.6]], 1.6, Fence::Boards),
            (&[[0.1, -2.3], [0.1, 0.1]], 1.6, Fence::Boards),
        ],
        trees: &[
            [-958.0, 520.5, 6.0, 8.8],
            [-966.5, 516.5, 2.0, 7.5],
            [-952.5, 520.0, 3.0, 8.0],
            [-954.0, 509.5, 2.0, 5.5],
        ],
        lot: &[[-961.0, 484.3], [-975.7, 488.4], [-964.7, 524.9], [-949.9, 520.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
