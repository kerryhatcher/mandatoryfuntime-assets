//! 1230 Hardeman Ave: a broad house of about 1890 with a dark roof in hips and gables and two brick chimneys. Its use as an office was agreed to in 2018.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0241"],
    address: "1230 Hardeman Ave",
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

crate::home_detail!(Vec2::new(-980.8, 507.8));

pub static HOME: Home = Home {
    at: [-977.28, 496.23, 163.9],
    floor: 32.38,
    coat: Coat {
        wall: C(0xe2ddcc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4b4e52),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.8, 13.9, 16.1], 4.6, 0.35, Crown::Hip(8.7)),
        Part::new([0.9, 16.1, 6.9, 20.0], 3.4, 0.35, Crown::Shed(On::Front(0.0), 5.2)),
        Part::new([1.2, 2.74, 5.4, 8.0], 4.6, 0.35, Crown::Deep(7.2)).on(4.2),
    ],
    walls: &[
        (
            On::Front(2.8),
            &[
                hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15]),
                sash(&[1.74, 5.21, 8.69, 12.16], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.1),
            &[sash(&[8.58, 12.12], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.46, 7.79, 11.11, 14.44], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(13.9),
            &[sash(&[4.46, 7.79, 11.11, 14.44], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Glazed, &[5.4], 0.45, [0.0, 2.1]),
                sash(&[2.4], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (On::Left(0.9), &[sash(&[18.05], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(6.9), &[sash(&[18.05], 0.46, [0.65, 2.75]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.4, 13.9, 2.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Square(0.12),
            posts: &[
                [0.3, 0.7],
                [2.96, 0.7],
                [5.62, 0.7],
                [8.28, 0.7],
                [10.94, 0.7],
                [13.6, 0.7],
                [0.3, 2.7],
                [13.6, 2.7],
            ],
            rails: &[
                &[[0.5, 0.7], [2.76, 0.7]],
                &[[3.16, 0.7], [5.42, 0.7]],
                &[[8.48, 0.7], [10.74, 0.7]],
                &[[11.14, 0.7], [13.4, 0.7]],
                &[[0.3, 0.9], [0.3, 2.5]],
                &[[13.6, 0.9], [13.6, 2.5]],
            ],
            steps: &[([6.8, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 20.0, 6.2, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.77, 12.87],
            half: [0.5, 0.4],
            top: 9.24,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.31, 9.4],
            half: [0.5, 0.4],
            top: 9.04,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.8, -1.1], [6.8, -8.5]], 1.4)],
        coolers: &[[-0.6, 17.6]],
        trees: &[
            [-975.0, 523.5, 5.5, 18.7],
            [-970.5, 526.0, 5.0, 17.9],
            [-990.5, 494.5, 3.0, 4.5],
            [-976.5, 492.0, 3.5, 4.3],
        ],
        lot: &[[-975.7, 488.4], [-991.4, 492.7], [-981.4, 529.6], [-964.7, 524.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
