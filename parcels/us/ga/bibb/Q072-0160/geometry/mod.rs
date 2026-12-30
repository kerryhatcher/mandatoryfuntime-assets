//! 190 College Street: a house of two storeys from about 1890 with a steep red-brown roof and a flat porch roof across its front.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0160"],
    address: "190 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, windows, doors and porch posts of all sides: no photo was found, so they follow the houses beside it",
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

crate::home_detail!(Vec2::new(-1055.0, -168.0));

pub static HOME: Home = Home {
    at: [-1067.15, -170.71, 74.0],
    floor: 31.1,
    coat: Coat {
        wall: C(0xd9d2bd),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6b4a3e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 4.4, 12.6, 14.4], 7.2, 0.35, Crown::Wide(10.4)),
        Part::new([5.7, 3.6, 12.6, 14.6], 7.2, 0.35, Crown::Hip(11.4)),
        Part::new([0.8, 14.4, 8.3, 23.4], 7.2, 0.1, Crown::Flat(0.0)),
        Part::new([8.3, 14.6, 11.4, 20.0], 4.6, 0.1, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(4.4),
            &[
                sash(&[2.05, 4.35], 0.48, [4.5, 6.4]),
                sash(&[2.0, 3.6], 0.48, [0.5, 2.6]),
            ],
        ),
        (
            On::Front(3.6),
            &[
                sash(&[7.6, 10.8], 0.48, [0.5, 2.6]),
                sash(&[7.6, 10.8], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Right(12.6),
            &[
                sash(&[6.0, 9.2, 12.4], 0.48, [0.6, 2.6]),
                sash(&[6.0, 9.2, 12.4], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[6.5, 9.5, 12.5], 0.48, [0.6, 2.6]),
                sash(&[6.5, 9.5, 12.5], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[16.33, 19.0, 21.67], 0.48, [0.6, 2.6]),
                sash(&[16.33, 19.0, 21.67], 0.48, [4.5, 6.4]),
            ],
        ),
        (On::Right(11.4), &[sash(&[16.15, 18.45], 0.45, [0.6, 2.4])]),
        (
            On::Back(23.4),
            &[sash(&[2.9, 6.3], 0.48, [0.6, 2.6]), sash(&[2.9, 6.3], 0.48, [4.5, 6.4])],
        ),
        (On::Front(4.4), &[hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.25])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.3, 12.2, 3.6],
            y: [-0.06, 3.0],
            beam: 0.75,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[[0.7, 0.6], [3.0, 0.6], [6.4, 0.6], [9.2, 0.6], [11.8, 0.6]],
            rails: &[
                &[[0.9, 0.6], [2.8, 0.6]],
                &[[6.6, 0.6], [9.0, 0.6]],
                &[[9.4, 0.6], [11.6, 0.6]],
                &[[0.7, 3.5], [0.7, 0.8]],
                &[[11.8, 0.8], [11.8, 3.5]],
            ],
            steps: &[([5.0, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.5, 3.6, 5.7, 4.4],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.4, 20.0, 10.8, 22.0],
            y: [-0.06, 2.4],
            beam: 0.3,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[[8.6, 21.8], [10.6, 21.8]],
            steps: &[([9.6, 22.0], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.6, 9.8],
            half: [0.5, 0.4],
            top: 12.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.2, 11.4],
            half: [0.35, 0.5],
            top: 11.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[
            &[[0.4, -0.9], [3.9, -0.9], [3.9, 0.2], [0.4, 0.2]],
            &[[6.1, -0.9], [12.0, -0.9], [12.0, 0.2], [6.1, 0.2]],
        ],
        paths: &[(Mat::Concrete, &[[5.0, -0.8], [5.0, -5.4]], 1.6)],
        hedges: &[
            (&[[0.7, -0.4], [3.5, -0.4]], 0.7, 0.7),
            (&[[6.5, -0.4], [11.7, -0.4]], 0.7, 0.7),
        ],
        coolers: &[[9.4, 24.0]],
        trees: &[
            [-1024.0, -180.0, 7.0, 25.5],
            [-1025.0, -170.5, 7.0, 21.6],
            [-1034.0, -172.0, 3.5, 20.7],
        ],
        lot: &[
            [-1022.0, -185.6],
            [-1067.4, -171.6],
            [-1063.2, -156.9],
            [-1017.7, -170.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
