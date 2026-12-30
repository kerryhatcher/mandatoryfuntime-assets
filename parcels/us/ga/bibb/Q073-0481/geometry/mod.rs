//! 1051 College Street: a flat-roofed block of two storeys among the houses, with a concrete court in front.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0481"],
    address: "1051 College St",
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
            what: "White roof behind low walls, the canopy at the back, the court and the round tank",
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

crate::home_detail!(Vec2::new(-1021.6, 1188.3));

pub static HOME: Home = Home {
    at: [-1013.95, 1193.50, -91.0],
    floor: 34.73,
    coat: Coat {
        wall: C(0xa0604a),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xe9e6dc),
        shutter: C(0x2a302e),
        roof: C(0xd8d8d3),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 1.63, 10.89, 14.5], 7.2, 0.12, Crown::Flat(0.0)),
        Part::new([3.32, 14.5, 9.24, 18.15], 3.2, 0.12, Crown::Flat(0.0)),
        Part::new([7.57, 29.92, 12.21, 36.46], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.63),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[1.9, 9.09], 0.46, [0.65, 2.75]),
                sash(&[1.0, 9.9], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Back(14.5),
            &[
                sash(&[1.6, 10.0], 0.46, [0.65, 2.75]),
                sash(&[1.9, 5.5, 9.09], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[3.24, 6.46, 9.67, 12.89], 0.46, [0.65, 2.75]),
                sash(&[3.24, 6.46, 9.67, 12.89], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(10.89),
            &[
                sash(&[3.24, 6.46, 9.67, 12.89], 0.46, [0.65, 2.75]),
                sash(&[3.24, 6.46, 9.67, 12.89], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Back(18.15),
            &[
                hole(Kind::Glazed, &[7.76], 0.45, [0.0, 2.1]),
                sash(&[4.8], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(3.32), &[sash(&[16.32], 0.46, [0.65, 2.55])]),
        (On::Right(9.24), &[sash(&[16.32], 0.46, [0.65, 2.55])]),
        (On::Front(29.92), &[hole(Kind::Garage, &[9.89], 1.25, [-1.05, 1.1])]),
    ],
    porches: &[
        Porch {
            deck: [2.0, 0.0, 9.0, 1.63],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [2.3, 0.3],
                [4.35, 0.3],
                [6.45, 0.3],
                [8.7, 0.3],
                [2.3, 1.53],
                [8.7, 1.53],
            ],
            steps: &[([5.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.96, 18.15, 8.56, 19.25],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.76, 19.25], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-0.8, -7.6], [12.0, -7.6], [12.0, -1.4], [-0.8, -1.4]])],
        paths: &[(Mat::Concrete, &[[5.4, -1.5], [5.4, -5.4]], 1.4)],
        trees: &[
            [-1037.0, 1182.0, 3.5, 16.8],
            [-1047.0, 1194.5, 4.5, 6.5],
            [-1043.0, 1189.5, 1.5, 8.4],
        ],
        lot: &[
            [-1016.0, 1180.8],
            [-1048.4, 1180.2],
            [-1048.1, 1194.8],
            [-1015.9, 1194.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
