//! 1034 Walnut Street: a block of two town houses with two storeys over a floor for cars, with a gallery along the front, above a shared drive.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0229"],
    address: "1034 Walnut St",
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
            what: "Dark roof with two gables, white rails, the shared drive with its islands",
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

crate::home_detail!(Vec2::new(-784.4, -172.6));

pub static HOME: Home = Home {
    at: [-777.01, -181.66, 179.9],
    floor: 27.20,
    coat: Coat {
        wall: C(0x9aa79b),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55585b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.55, 2.41, 14.99, 16.52], 6.2, 0.35, Crown::Wide(9.6)),
        Part::new([3.4, 1.9, 7.2, 8.0], 6.22, 0.3, Crown::Deep(8.8)),
        Part::new([9.2, 1.9, 13.0, 8.0], 6.22, 0.3, Crown::Deep(8.8)),
    ],
    walls: &[
        (On::Front(2.41), &[sash(&[3.23, 13.31], 0.46, [0.65, 2.55])]),
        (
            On::Front(1.9),
            &[
                hole(Kind::Glazed, &[5.2], 0.48, [0.0, 2.15]),
                sash(&[6.59, 9.95], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(16.52),
            &[
                hole(Kind::Glazed, &[9.95], 0.45, [0.0, 2.1]),
                sash(&[3.23, 6.59, 13.31], 0.46, [0.65, 2.55]),
                sash(&[3.23, 6.59, 9.95, 13.31], 0.46, [3.85, 5.6]),
            ],
        ),
        (
            On::Left(1.55),
            &[
                sash(&[3.82, 6.64, 9.46, 12.29, 15.11], 0.46, [0.65, 2.55]),
                sash(&[3.82, 6.64, 9.46, 12.29, 15.11], 0.46, [3.85, 5.6]),
                sash(&[9.46], 0.36, [6.55, 7.65]),
            ],
        ),
        (
            On::Right(14.99),
            &[
                sash(&[3.82, 6.64, 9.46, 12.29, 15.11], 0.46, [0.65, 2.55]),
                sash(&[3.82, 6.64, 9.46, 12.29, 15.11], 0.46, [3.85, 5.6]),
                sash(&[9.46], 0.36, [6.55, 7.65]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.55, 0.21, 14.99, 2.41],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.85, 0.51],
                [4.15, 0.51],
                [6.25, 0.51],
                [6.99, 0.51],
                [9.55, 0.51],
                [12.12, 0.51],
                [14.69, 0.51],
                [1.85, 2.31],
                [14.69, 2.31],
            ],
            rails: &[
                &[[2.05, 0.51], [3.95, 0.51]],
                &[[7.19, 0.51], [9.35, 0.51]],
                &[[9.75, 0.51], [11.92, 0.51]],
                &[[12.32, 0.51], [14.49, 0.51]],
                &[[1.85, 0.71], [1.85, 2.11]],
                &[[14.69, 0.71], [14.69, 2.11]],
            ],
            steps: &[([5.2, 0.21], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.15, 16.52, 10.75, 17.62],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.95, 17.62], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[-4.5, -8.6], [18.0, -8.6], [18.0, -0.6], [-4.5, -0.6]])],
        paths: &[(Mat::Concrete, &[[5.2, -1.29], [5.2, -23.19]], 1.4)],
        trees: &[
            [-780.0, -160.5, 7.0, 21.0],
            [-786.0, -158.5, 7.0, 19.6],
            [-785.1, -190.6, 4.0, 6.2],
        ],
        lot: &[
            [-778.4, -204.5],
            [-787.4, -204.7],
            [-787.7, -157.6],
            [-777.5, -157.3],
            [-778.6, -196.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
