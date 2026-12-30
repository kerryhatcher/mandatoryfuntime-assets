//! 1177 Adams St: a tall house of about 1875 to 1890 with a steep roof round a flat top, two chimneys and a long porch with a white edge.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0385"],
    address: "1177 Adams St",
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

crate::home_detail!(Vec2::new(-1294.5, 1381.5));

pub static HOME: Home = Home {
    at: [-1286.56, 1388.95, -89.7],
    floor: 33.32,
    coat: Coat {
        wall: C(0xe9e5da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55585d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.8, 2.05, 14.0, 16.3],
            7.4,
            0.35,
            Crown::Deck([4.7, 7.0, 8.6, 11.2], 12.0),
        ),
        Part::new([0.8, 16.3, 14.0, 20.0], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([9.3, 20.0, 14.0, 21.4], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([8.6, 2.0, 13.2, 9.0], 7.4, 0.4, Crown::Deep(10.8)).on(7.0),
    ],
    walls: &[
        (
            On::Front(2.05),
            &[
                hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15]),
                sash(&[2.45, 9.05, 12.35], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.3),
            &[sash(&[2.45, 5.75, 9.05, 12.35], 0.46, [4.45, 6.4]).panes([2, 1])],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[3.47, 6.33, 9.18, 12.02, 14.88], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.47, 6.33, 9.18, 12.02, 14.88], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Right(14.0),
            &[
                sash(&[3.47, 6.33, 9.18, 12.02, 14.88], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.47, 6.33, 9.18, 12.02, 14.88], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.0),
            &[sash(&[2.2, 5.0, 7.8], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Left(0.8), &[sash(&[18.15], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(14.0), &[sash(&[18.15], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Back(21.4),
            &[
                hole(Kind::Glazed, &[12.82], 0.45, [0.0, 2.1]),
                sash(&[10.48], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (On::Left(9.3), &[sash(&[20.7], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(14.0), &[sash(&[20.7], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Front(2.0), &[sash(&[10.9], 0.45, [7.9, 9.2])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, -0.6, 14.0, 2.05],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[
                [0.7, -0.3],
                [3.3, -0.3],
                [5.75, -0.3],
                [7.85, -0.3],
                [8.5, -0.3],
                [11.1, -0.3],
                [13.7, -0.3],
                [0.7, 1.95],
                [13.7, 1.95],
            ],
            rails: &[
                &[[0.9, -0.3], [3.1, -0.3]],
                &[[3.5, -0.3], [5.55, -0.3]],
                &[[8.7, -0.3], [10.9, -0.3]],
                &[[11.3, -0.3], [13.5, -0.3]],
                &[[0.7, -0.1], [0.7, 1.75]],
                &[[13.7, -0.1], [13.7, 1.75]],
            ],
            steps: &[([6.8, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.02, 21.4, 13.62, 22.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.82, 22.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.0, 8.6],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.9, 13.3],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.8, -2.1], [6.8, -17.0]], 1.4)],
        trees: &[
            [-1320.5, 1387.0, 7.0, 18.7],
            [-1322.0, 1381.5, 7.0, 18.0],
            [-1317.0, 1381.0, 4.0, 16.0],
        ],
        lot: &[
            [-1277.7, 1373.5],
            [-1324.4, 1373.9],
            [-1324.4, 1391.5],
            [-1277.6, 1391.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
