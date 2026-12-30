//! 1246 Hardeman Ave: a house of about 1900, one storey high under a tall grey roof, with a white-roofed porch, three pale chimneys and a long wing behind.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0242"],
    address: "1246 Hardeman Ave",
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
    also: &[Vec2::new(-999.7, 528.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-999.7, 512.2));

pub static HOME: Home = Home {
    at: [-994.90, 499.68, 162.1],
    floor: 32.29,
    coat: Coat {
        wall: C(0xe8e4d8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x76797c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 3.8, 15.6, 14.8], 3.6, 0.35, Crown::Hip(8.0)),
        Part::new([10.2, 0.7, 15.6, 3.8], 3.6, 0.35, Crown::Deep(6.4)),
        Part::new([10.2, 14.8, 15.8, 29.0], 3.0, 0.35, Crown::Deep(5.4)),
    ],
    walls: &[
        (
            On::Front(3.8),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[2.0, 5.2], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(14.8),
            &[sash(&[2.0, 5.2, 8.4], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Left(0.4),
            &[sash(&[5.17, 7.92, 10.68, 13.43], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(15.6),
            &[sash(&[5.17, 7.92, 10.68, 13.43], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Front(0.7),
            &[
                sash(&[11.55, 14.25], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[12.9], 0.36, [3.95, 5.05]).panes([2, 1]),
            ],
        ),
        (On::Back(3.8), &[sash(&[12.9], 0.36, [3.95, 5.05]).panes([2, 1])]),
        (On::Left(10.2), &[sash(&[2.25], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(15.6), &[sash(&[2.25], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Back(29.0),
            &[
                hole(Kind::Glazed, &[14.4], 0.45, [0.0, 2.1]),
                sash(&[11.6], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[13.0], 0.36, [3.35, 4.32]).panes([2, 1]),
            ],
        ),
        (
            On::Left(10.2),
            &[sash(&[16.22, 19.06, 21.9, 24.74, 27.58], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(15.8),
            &[sash(&[16.22, 19.06, 21.9, 24.74, 27.58], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.7, 10.2, 3.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.7, 1.0], [3.77, 1.0], [6.83, 1.0], [9.9, 1.0], [0.7, 3.7]],
            rails: &[
                &[[0.9, 1.0], [3.57, 1.0]],
                &[[3.97, 1.0], [6.63, 1.0]],
                &[[0.7, 1.2], [0.7, 3.5]],
            ],
            steps: &[([8.0, 0.7], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.6, 29.0, 15.2, 30.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.4, 30.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.52, 12.03],
            half: [0.5, 0.4],
            top: 8.91,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.44, 9.88],
            half: [0.5, 0.4],
            top: 8.51,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.7, 15.89],
            half: [0.5, 0.4],
            top: 8.41,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-3.2, -6.0], [-0.6, -6.0], [-0.6, 2.0], [-3.2, 2.0]])],
        paths: &[(Mat::Concrete, &[[8.0, -0.8], [8.0, -6.95]], 1.4)],
        trees: &[
            [-986.5, 525.0, 7.0, 18.0],
            [-987.0, 518.5, 6.5, 15.3],
            [-992.0, 523.0, 2.5, 13.7],
            [-992.0, 517.5, 2.5, 13.3],
        ],
        lot: &[[-991.4, 492.7], [-1011.5, 498.3], [-1001.5, 535.3], [-981.4, 529.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
