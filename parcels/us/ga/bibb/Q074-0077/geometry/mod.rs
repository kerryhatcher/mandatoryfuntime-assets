//! 991 Walnut Street: a low mint-green house with its gable to the street over a deep porch on thin posts, at the corner of Franklin Street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0077"],
    address: "991 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Mint boards, teal base, white trim and posts, small vent and brackets in the gable, two doors, windows with small panes, steps and walk; the back with a small gabled stoop, a vent and a white rail",
            known: Known::Seen,
            from: "Photos of 1987 and 2024 in a county planning packet",
        },
        Evidence {
            what: "The porch: 5.5 by 3.0 m",
            known: Known::Measured,
            from: "Plan in the same packet",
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

crate::home_detail!(Vec2::new(-672.7, -237.9));

pub static HOME: Home = Home {
    at: [-677.68, -227.49, -0.6],
    floor: 14.15,
    coat: Coat {
        wall: C(0xb4dccb),
        boards: Some(0.14),
        base: C(0x1f7a72),
        trim: C(0xf4f4ef),
        shutter: C(0x2a302e),
        roof: C(0x8a7464),
        door: C(0x3a4a48),
    },
    parts: &[Part::new([0.63, 3.05, 10.29, 20.67], 2.95, 0.35, Crown::Deep(5.6))],
    walls: &[
        (
            On::Front(3.05),
            &[
                hole(Kind::Glazed, &[5.3], 0.48, [0.0, 2.15]),
                sash(&[2.24, 8.68], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(20.67),
            &[
                hole(Kind::Glazed, &[5.46], 0.45, [0.0, 2.1]),
                sash(&[2.24, 8.68], 0.46, [0.65, 2.55]),
                sash(&[5.46], 0.36, [3.3, 4.4]),
            ],
        ),
        (
            On::Left(0.63),
            &[sash(&[4.52, 7.46, 10.39, 13.33, 16.27, 19.2], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(10.29),
            &[sash(&[4.52, 7.46, 10.39, 13.33, 16.27, 19.2], 0.46, [0.65, 2.55])],
        ),
        (On::Front(3.05), &[hole(Kind::Louvre, &[5.46], 0.3, [4.3, 4.8])]),
    ],
    porches: &[
        Porch {
            deck: [0.63, 0.0, 10.29, 3.05],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.07),
            posts: &[
                [0.93, 0.3],
                [3.95, 0.3],
                [6.97, 0.3],
                [9.99, 0.3],
                [0.93, 2.95],
                [9.99, 2.95],
            ],
            steps: &[([5.3, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.66, 20.67, 6.26, 21.77],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.46, 21.77], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.3, -1.5], [5.3, -7.9]], 1.4)],
        trees: &[[-680.0, -243.5, 3.0, 11.6]],
        lot: &[
            [-668.7, -262.8],
            [-680.9, -262.2],
            [-679.8, -226.1],
            [-667.9, -226.1],
            [-668.5, -243.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
