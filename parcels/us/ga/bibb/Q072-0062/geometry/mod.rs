//! 1037 Walnut Street: a broad low house of 1880 under a grey hip roof, with a red brick drive.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0062"],
    address: "1037 Walnut St",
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
            what: "The brick drive and the gravel for cars",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-795.4, -238.0));

pub static HOME: Home = Home {
    at: [-803.99, -228.44, 0.4],
    floor: 19.81,
    coat: Coat {
        wall: C(0xdcd7c6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8c8e90),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.2, 3.0, 15.5, 17.01], 3.1, 0.35, Crown::Hip(6.7)),
        Part::new([9.79, 17.01, 15.12, 21.9], 3.1, 0.35, Crown::Deep(4.4)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.63, 5.49, 11.21, 14.07], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(17.01), &[sash(&[2.6, 5.4, 8.2], 0.46, [0.65, 2.55])]),
        (
            On::Left(1.2),
            &[sash(&[4.4, 7.2, 10.01, 12.81, 15.61], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(15.5),
            &[sash(&[4.4, 7.2, 10.01, 12.81, 15.61], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(21.9),
            &[
                hole(Kind::Glazed, &[13.79], 0.45, [0.0, 2.1]),
                sash(&[11.12], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(9.79), &[sash(&[18.23, 20.68], 0.46, [0.65, 2.55])]),
        (On::Right(15.12), &[sash(&[18.23, 20.68], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [1.2, 0.94, 15.5, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [1.5, 1.24],
                [4.24, 1.24],
                [6.55, 1.24],
                [8.65, 1.24],
                [9.72, 1.24],
                [12.46, 1.24],
                [15.2, 1.24],
                [1.5, 2.9],
                [15.2, 2.9],
            ],
            rails: &[
                &[[1.7, 1.24], [4.04, 1.24]],
                &[[4.44, 1.24], [6.35, 1.24]],
                &[[8.85, 1.24], [9.52, 1.24]],
                &[[9.92, 1.24], [12.26, 1.24]],
                &[[12.66, 1.24], [15.0, 1.24]],
                &[[1.5, 1.44], [1.5, 2.7]],
                &[[15.2, 1.44], [15.2, 2.7]],
            ],
            steps: &[([7.6, 0.94], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.99, 21.9, 14.59, 23.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.79, 23.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.7, 8.5],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[8.6, -8.6], [11.0, -8.6], [11.0, -0.9], [8.6, -0.9]])],
        paths: &[(Mat::Concrete, &[[7.6, -0.56], [7.6, -8.46]], 1.4)],
        lot: &[
            [-790.5, -265.1],
            [-804.5, -265.4],
            [-804.5, -230.0],
            [-790.2, -229.8],
            [-790.5, -238.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
