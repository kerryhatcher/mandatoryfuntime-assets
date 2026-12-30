//! 1016 Walnut Street: a long low house under a grey-brown hip roof with a gable at the front, behind a white fence.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0072"],
    address: "1016 Walnut St",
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

crate::home_detail!(Vec2::new(-722.4, -184.1));

pub static HOME: Home = Home {
    at: [-717.04, -194.02, -179.6],
    floor: 20.10,
    coat: Coat {
        wall: C(0xe2dfd3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7f7a74),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 2.7, 10.4, 19.82], 3.0, 0.35, Crown::Hip(6.2)),
        Part::new([4.98, 19.82, 8.1, 22.33], 2.7, 0.12, Crown::Flat(0.0)),
        Part::new([3.9, 0.1, 8.5, 7.0], 3.02, 0.3, Crown::Deep(5.4)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[1.82, 5.25, 8.68], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(19.82), &[sash(&[1.3, 3.7, 9.25], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.1),
            &[sash(&[4.13, 6.98, 9.83, 12.69, 15.54, 18.39], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(10.4),
            &[sash(&[4.13, 6.98, 9.83, 12.69, 15.54, 18.39], 0.46, [0.65, 2.55])],
        ),
        (On::Back(22.33), &[hole(Kind::Glazed, &[6.54], 0.45, [0.0, 2.1])]),
        (On::Left(4.98), &[sash(&[21.07], 0.46, [0.65, 2.35])]),
        (On::Right(8.1), &[sash(&[21.07], 0.46, [0.65, 2.35])]),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.24, 10.4, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [0.4, 0.54],
                [2.82, 0.54],
                [5.25, 0.54],
                [7.68, 0.54],
                [10.1, 0.54],
                [0.4, 2.6],
                [10.1, 2.6],
            ],
            rails: &[
                &[[0.6, 0.54], [2.62, 0.54]],
                &[[3.02, 0.54], [5.05, 0.54]],
                &[[7.88, 0.54], [9.9, 0.54]],
                &[[0.4, 0.74], [0.4, 2.4]],
                &[[10.1, 0.74], [10.1, 2.4]],
            ],
            steps: &[([6.6, 0.24], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.74, 22.33, 7.34, 23.43],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.54, 23.43], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.26], [6.6, -10.66]], 1.4)],
        trees: &[[-730.0, -196.0, 2.5, 9.2]],
        lot: &[[-720.7, -196.5], [-732.2, -196.8], [-731.9, -172.0], [-720.6, -171.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
