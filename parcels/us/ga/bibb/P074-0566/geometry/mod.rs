//! 1673 Coleman Avenue: a lawn with a long open shed under a metal roof. No house stands here.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0566"],
    address: "1673 Coleman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "What the shed is for, its posts and its open sides",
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

crate::home_detail!(Vec2::new(-1446.8, 1545.7));

pub static HOME: Home = Home {
    at: [-1454.72, 1548.96, -1.3],
    floor: 37.12,
    coat: Coat {
        wall: C(0xb9bdbd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xaab2b6),
        door: C(0x3a2a22),
    },
    parts: &[],
    walls: &[],
    porches: &[Porch {
        deck: [0.0, 0.0, 14.7, 7.3],
        y: [-0.06, 1.85],
        beam: 0.35,
        over: 0.35,
        roof: Crown::Shed(On::Front(0.0), 2.75),
        post: Post::Square(0.06),
        posts: &[
            [0.3, 0.3],
            [3.12, 0.3],
            [5.94, 0.3],
            [8.76, 0.3],
            [11.58, 0.3],
            [14.4, 0.3],
            [0.3, 2.6],
            [0.3, 4.9],
            [0.3, 7.2],
            [14.4, 2.6],
            [14.4, 4.9],
            [14.4, 7.2],
            [3.12, 7.0],
            [5.94, 7.0],
            [8.76, 7.0],
            [11.58, 7.0],
        ],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    yard: Yard {
        fences: &[(&[[0.4, -14.4], [13.4, -13.6]], 1.6, Fence::Boards)],
        lot: &[
            [-1440.1, 1536.2],
            [-1457.2, 1536.3],
            [-1456.5, 1571.4],
            [-1439.7, 1571.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
