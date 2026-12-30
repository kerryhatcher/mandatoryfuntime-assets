//! 950 Walnut Street: a tall house of 1890 under a steep grey roof with gables, with a low porch across the front.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0063"],
    address: "950 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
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

crate::home_detail!(Vec2::new(-601.6, -185.5));

pub static HOME: Home = Home {
    at: [-595.73, -194.76, -179.6],
    floor: 8.84,
    coat: Coat {
        wall: C(0xd8d3c2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7c7e80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 3.45, 10.3, 13.9], 7.0, 0.35, Crown::Hip(11.5)),
        Part::new([1.22, 13.9, 9.4, 19.87], 3.4, 0.35, Crown::Deep(5.7)),
    ],
    walls: &[
        (
            On::Front(3.45),
            &[
                hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15]),
                sash(&[2.22, 5.45, 8.68], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(13.9), &[sash(&[2.22, 5.45, 8.68], 0.46, [4.25, 6.2])]),
        (
            On::Left(0.6),
            &[
                sash(&[5.19, 8.68, 12.16], 0.46, [0.65, 2.75]),
                sash(&[5.19, 8.68, 12.16], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(10.3),
            &[
                sash(&[5.19, 8.68, 12.16], 0.46, [0.65, 2.75]),
                sash(&[5.19, 8.68, 12.16], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(19.87),
            &[
                hole(Kind::Glazed, &[5.31], 0.45, [0.0, 2.1]),
                sash(&[2.58, 8.04], 0.46, [0.65, 2.75]),
                sash(&[5.31], 0.36, [3.75, 4.67]),
            ],
        ),
        (On::Left(1.22), &[sash(&[15.39, 18.38], 0.46, [0.65, 2.75])]),
        (On::Right(9.4), &[sash(&[15.39, 18.38], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.0, 10.95, 3.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[
                [0.9, 0.3],
                [3.34, 0.3],
                [5.77, 0.3],
                [8.21, 0.3],
                [10.65, 0.3],
                [0.9, 3.35],
                [10.65, 3.35],
            ],
            rails: &[
                &[[1.1, 0.3], [3.14, 0.3]],
                &[[3.54, 0.3], [5.57, 0.3]],
                &[[8.41, 0.3], [10.45, 0.3]],
                &[[0.9, 0.5], [0.9, 3.15]],
                &[[10.65, 0.5], [10.65, 3.15]],
            ],
            steps: &[([6.8, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.51, 19.87, 6.11, 20.97],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.31, 20.97], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.6, 9.2],
        half: [0.5, 0.4],
        top: 12.3,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.8, -1.5], [6.8, -9.15]], 1.4)],
        fences: &[(&[[13.1, 23.9], [13.0, 38.9]], 1.6, Fence::Boards)],
        trees: &[
            [-604.0, -168.0, 5.5, 22.5],
            [-605.5, -162.0, 6.5, 23.4],
            [-607.0, -172.0, 3.5, 22.4],
            [-602.5, -154.0, 3.5, 18.2],
            [-608.5, -154.0, 6.5, 12.8],
        ],
        lot: &[
            [-598.3, -195.2],
            [-609.4, -195.4],
            [-609.4, -152.7],
            [-597.7, -152.5],
            [-598.6, -156.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
