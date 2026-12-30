//! 630 Orange St: a pale grey-white house of about 1900 with two storeys, two small gabled dormers in its roof and a white porch on slender columns, half behind an oak.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0270"],
    address: "630 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, brick base, roof with two dormers, porch, columns, rail, brick steps at the left, walk with iron rails, fence, hedge, oak",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Car park and terraces behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The windows and the door behind the trees",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-657.1, 632.8));

pub static HOME: Home = Home {
    at: [-669.58, 625.92, 90.7],
    floor: 31.96,
    coat: Coat {
        wall: C(0xdedfdb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f4f0),
        shutter: C(0x2a302e),
        roof: C(0x7f8285),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.5, 3.2, 10.8, 18.8], 7.6, 0.35, Crown::Hip(10.8)),
        Part::new([7.2, 18.8, 11.9, 22.8], 4.4, 0.35, Crown::Shed(On::Front(0.0), 6.4)),
        Part::new([0.1, 5.6, 1.5, 10.4], 7.6, 0.35, Crown::Hip(9.0)),
        Part::new([10.8, 8.2, 11.8, 16.0], 7.0, 0.35, Crown::Hip(8.6)),
        Part::new([3.4, 4.6, 4.8, 7.4], 9.4, 0.2, Crown::Deep(10.3)).on(8.0),
        Part::new([7.4, 4.6, 8.8, 7.4], 9.4, 0.2, Crown::Deep(10.3)).on(8.0),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[3.2], 0.48, [0.0, 2.15]),
                sash(&[6.15, 9.25], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                sash(&[2.9, 5.7], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.9, 5.7], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.5),
            &[
                sash(&[4.3, 11.8, 14.6, 17.4], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.3, 11.8, 14.6, 17.4], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Right(10.8),
            &[
                sash(&[4.4, 6.8, 17.4], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.4, 6.8, 17.4], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[10.73], 0.45, [0.0, 2.1]),
                sash(&[8.38], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (On::Left(7.2), &[sash(&[20.8], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(11.9), &[sash(&[20.8], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Front(5.6),
            &[
                sash(&[0.8], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[0.8], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Back(10.4),
            &[
                sash(&[0.8], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[0.8], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[6.8, 9.2], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[6.8, 9.2], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Right(11.8),
            &[
                sash(&[9.5, 12.1, 14.7], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[9.5, 12.1, 14.7], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (On::Front(4.6), &[sash(&[4.1, 8.1], 0.36, [8.5, 9.4]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [1.5, 0.2, 11.6, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Doric(0.11),
            posts: &[
                [1.8, 0.5],
                [4.25, 0.5],
                [6.55, 0.5],
                [8.92, 0.5],
                [11.3, 0.5],
                [1.8, 3.1],
                [11.3, 3.1],
            ],
            rails: &[
                &[[4.45, 0.5], [6.35, 0.5]],
                &[[6.75, 0.5], [8.72, 0.5]],
                &[[9.12, 0.5], [11.1, 0.5]],
                &[[1.8, 0.7], [1.8, 2.9]],
                &[[11.3, 0.7], [11.3, 2.9]],
            ],
            steps: &[([3.2, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.93, 22.8, 11.53, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.73, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.9, 18.1],
        half: [0.5, 0.4],
        top: 12.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[3.2, -1.3], [3.2, -5.95]], 1.4)],
        trees: &[
            [-642.5, 629.0, 6.5, 18.3],
            [-631.5, 638.5, 4.0, 8.4],
            [-672.5, 635.5, 3.0, 5.3],
            [-617.0, 629.0, 1.5, 8.8],
            [-638.5, 638.5, 2.5, 4.9],
        ],
        lot: &[
            [-600.3, 629.0],
            [-674.5, 628.4],
            [-674.5, 639.6],
            [-624.0, 640.4],
            [-624.1, 633.6],
            [-600.4, 632.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
