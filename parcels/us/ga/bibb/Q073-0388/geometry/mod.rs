//! 1374 Forsyth St: a dark blue cottage raised above a broad porch with white posts.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0388"],
    address: "1374 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Raised porch, brackets and crossed rails",
            known: Known::Seen,
            from: "Photo of the county assessor of 2017",
        },
        Evidence {
            what: "Navy siding with white trim and a brick chimney",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Rear wing and concrete walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Unseen openings, exact post spacing, planting sizes and hidden roof junctions",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1113.8, 862.7));

pub static HOME: Home = Home {
    at: [-1111.30, 849.97, 169.1],
    floor: 25.13,
    coat: Coat {
        wall: C(0x334660),
        boards: Some(0.14),
        base: C(0x293c58),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.32, 4.0, 11.92, 16.95], 4.05, 0.35, Crown::Wide(7.95)),
        Part::new([0.0, 16.95, 7.22, 22.72], 3.15, 0.35, Crown::Deep(5.25)),
    ],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[5.9], 0.48, [0.0, 2.15]),
                sash(&[1.77, 4.67, 7.57, 10.47], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(16.95), &[sash(&[8.32, 10.72], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.32),
            &[
                sash(&[5.62, 8.86, 12.09, 15.33], 0.46, [0.65, 2.75]),
                sash(&[10.47], 0.36, [4.4, 5.5]),
            ],
        ),
        (
            On::Right(11.92),
            &[
                sash(&[5.62, 8.86, 12.09, 15.33], 0.46, [0.65, 2.75]),
                sash(&[10.47], 0.36, [4.4, 5.5]),
            ],
        ),
        (
            On::Back(22.72),
            &[
                hole(Kind::Glazed, &[5.42], 0.45, [0.0, 2.1]),
                sash(&[1.8], 0.46, [0.65, 2.55]),
                sash(&[3.61], 0.36, [3.5, 4.3]),
            ],
        ),
        (On::Left(0.0), &[sash(&[18.39, 21.28], 0.46, [0.65, 2.55])]),
        (On::Right(7.22), &[sash(&[18.39, 21.28], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.32, 1.26, 11.92, 4.0],
            y: [-0.06, 3.3],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.095),
            posts: &[
                [0.62, 1.56],
                [3.37, 1.56],
                [4.85, 1.56],
                [6.95, 1.56],
                [8.87, 1.56],
                [11.62, 1.56],
                [0.62, 3.9],
                [11.62, 3.9],
            ],
            rails: &[
                &[[0.82, 1.56], [3.17, 1.56]],
                &[[3.57, 1.56], [4.65, 1.56]],
                &[[7.15, 1.56], [8.67, 1.56]],
                &[[9.07, 1.56], [11.42, 1.56]],
                &[[0.62, 1.76], [0.62, 3.7]],
                &[[11.62, 1.76], [11.62, 3.7]],
            ],
            steps: &[([5.9, 1.26], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.62, 22.72, 6.21, 23.82],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.42, 23.82], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.7, 9.0],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.9, -0.24], [5.9, -7.39]], 1.4)],
        trees: &[
            [-1099.5, 882.0, 7.0, 21.5],
            [-1107.5, 880.0, 5.0, 20.1],
            [-1120.5, 876.5, 7.0, 17.3],
            [-1105.0, 863.0, 2.5, 10.9],
            [-1105.0, 867.5, 3.0, 10.8],
        ],
        lot: &[[-1104.5, 850.2], [-1129.0, 851.3], [-1118.5, 889.7], [-1095.4, 884.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
