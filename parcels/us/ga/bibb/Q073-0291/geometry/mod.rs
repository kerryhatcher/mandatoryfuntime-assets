//! 1352 Hardeman Ave: a tall house of about 1880 behind two great evergreens, with a dark roof in hips and gables, two brick chimneys and a stair of wood up its side.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0291"],
    address: "1352 Hardeman Ave",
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

crate::home_detail!(Vec2::new(-1155.5, 558.0));

pub static HOME: Home = Home {
    at: [-1152.39, 544.43, 164.6],
    floor: 26.60,
    coat: Coat {
        wall: C(0xd8d0bf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4e5054),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.2, 12.0, 18.8], 7.0, 0.35, Crown::Hip(10.1)),
        Part::new([4.0, 18.8, 12.0, 24.2], 3.2, 0.35, Crown::Shed(On::Left(0.0), 5.4)),
    ],
    walls: &[
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.5, 7.5, 10.5], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[10.9], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                sash(&[1.9], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.9], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.86, 7.18, 10.5, 13.82, 17.14], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.86, 7.18, 10.5, 13.82, 17.14], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.0),
            &[
                sash(&[3.86, 7.18, 10.5, 13.82, 17.14], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.86, 7.18, 10.5, 13.82, 17.14], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Back(24.2),
            &[
                hole(Kind::Glazed, &[8.0], 0.45, [0.0, 2.1]),
                sash(&[5.33, 10.67], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(4.0),
            &[sash(&[20.15, 22.85], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(12.0),
            &[sash(&[20.15, 22.85], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.1, 9.8, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Square(0.12),
            posts: &[[0.3, 0.2], [3.37, 0.2], [6.43, 0.2], [9.5, 0.2], [0.3, 2.1], [9.5, 2.1]],
            rails: &[
                &[[0.5, 0.2], [3.17, 0.2]],
                &[[6.63, 0.2], [9.3, 0.2]],
                &[[0.3, 0.4], [0.3, 1.9]],
                &[[9.5, 0.4], [9.5, 1.9]],
            ],
            steps: &[([5.0, -0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.2, 24.2, 8.8, 25.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.0, 25.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.4, 15.81],
        half: [0.5, 0.4],
        top: 11.42,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.6], [5.0, -5.75]], 1.4)],
        walls: &[(&[[0.6, 26.4], [1.8, 36.4]], 0.3, 0.6, Mat::RedBrick)],
        trees: &[
            [-1162.5, 544.5, 4.0, 16.3],
            [-1154.5, 542.5, 3.5, 12.9],
            [-1151.0, 576.5, 2.0, 7.5],
            [-1145.0, 588.0, 4.0, 4.2],
        ],
        lot: &[[-1151.7, 537.9], [-1164.4, 541.3], [-1149.6, 593.1], [-1138.4, 590.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
