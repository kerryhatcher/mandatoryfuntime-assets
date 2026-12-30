//! 845 Tatnall St: a tall house of 1924 in red brick with two storeys, a gable with a small arched window at each side of its front and two chimneys.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0448"],
    address: "845 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, windows and front gables, from the side",
            known: Known::Seen,
            from: "Background of photos of 853, looked at only",
        },
        Evidence {
            what: "The entrance, the side porch and the back",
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

crate::home_detail!(Vec2::new(-1135.7, 992.8));

pub static HOME: Home = Home {
    at: [-1127.35, 997.89, -100.6],
    floor: 25.21,
    coat: Coat {
        wall: C(0x9c4a38),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf2efe6),
        shutter: C(0x2a302e),
        roof: C(0x7d8483),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.0, 13.3, 15.6], 5.5, 0.35, Crown::Hip(9.0)),
        Part::new([17.39, 15.2, 22.33, 21.35], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.9, -0.04, 4.9, 4.2], 5.5, 0.3, Crown::Deep(7.7)).on(5.4),
        Part::new([8.4, -0.04, 12.4, 4.2], 5.5, 0.3, Crown::Deep(7.7)).on(5.4),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[6.3], 0.48, [0.0, 2.15]),
                sash(&[1.66, 4.99, 8.31, 11.64], 0.46, [0.65, 2.35]).panes([3, 2]),
                sash(&[1.66, 4.99, 8.31, 11.64], 0.46, [3.5, 5.05]).panes([3, 2]),
            ],
        ),
        (
            On::Back(15.6),
            &[
                hole(Kind::Glazed, &[8.31], 0.45, [0.0, 2.1]),
                sash(&[1.66, 4.99, 11.64], 0.46, [0.65, 2.35]).panes([3, 2]),
                sash(&[1.66, 4.99, 8.31, 11.64], 0.46, [3.5, 5.05]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[1.56, 4.68, 7.8, 10.92, 14.04], 0.46, [0.65, 2.35]).panes([3, 2]),
                sash(&[1.56, 4.68, 7.8, 10.92, 14.04], 0.46, [3.5, 5.05]).panes([3, 2]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[1.56, 4.68, 7.8, 10.92, 14.04], 0.46, [0.65, 2.35]).panes([3, 2]),
                sash(&[7.27, 10.6, 13.93], 0.46, [3.5, 5.05]).panes([3, 2]),
            ],
        ),
        (On::Front(15.2), &[hole(Kind::Garage, &[19.86], 1.25, [-0.65, 1.5])]),
        (
            On::Front(-0.04),
            &[hole(Kind::Arched(1), &[2.9, 10.4], 0.3, [6.0, 6.7])],
        ),
    ],
    porches: &[
        Porch {
            deck: [13.3, 1.3, 16.4, 5.7],
            y: [-0.06, 2.45],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[13.6, 1.6], [16.1, 1.6], [16.1, 5.6], [13.6, 5.4]],
            rails: &[
                &[[13.8, 1.6], [15.9, 1.6]],
                &[[16.1, 1.8], [16.1, 5.4]],
                &[[13.8, 5.4], [15.9, 5.4]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.51, 15.6, 9.11, 16.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.31, 16.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.9, 4.3],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8c4434),
        },
        Stack {
            at: [11.3, 4.3],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8c4434),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.3, -1.5], [6.3, -5.4]], 2.0)],
        coolers: &[[-1.0, 7.6]],
        trees: &[[-1141.0, 985.0, 1.5, 6.3]],
        lot: &[
            [-1123.4, 981.0],
            [-1154.4, 979.4],
            [-1148.2, 1003.9],
            [-1120.4, 999.2],
            [-1121.2, 992.9],
            [-1122.2, 986.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
