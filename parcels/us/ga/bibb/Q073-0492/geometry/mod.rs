//! 1064 College Street: a house of 1900 with two storeys under a dark roof with its gable to the street.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0492"],
    address: "1064 College St",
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

crate::home_detail!(Vec2::new(-971.8, 1191.5));

pub static HOME: Home = Home {
    at: [-981.98, 1186.50, 90.3],
    floor: 34.02,
    coat: Coat {
        wall: C(0xdcdcd3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x54575b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.41, 2.95, 9.68, 15.45], 6.4, 0.35, Crown::Deep(9.5)),
        Part::new([0.41, 15.45, 8.0, 21.35], 2.9, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15]),
                sash(&[5.04, 8.13], 0.46, [0.65, 2.55]),
                sash(&[8.85], 0.46, [3.95, 5.7]),
                sash(&[5.04], 0.36, [6.75, 7.85]),
            ],
        ),
        (
            On::Back(15.45),
            &[
                sash(&[8.85], 0.46, [0.65, 2.55]),
                sash(&[1.95, 5.04, 8.13], 0.46, [3.95, 5.7]),
                sash(&[5.04], 0.36, [6.75, 7.85]),
            ],
        ),
        (
            On::Left(0.41),
            &[
                sash(&[4.51, 7.64, 10.76, 13.89], 0.46, [0.65, 2.55]),
                sash(&[4.51, 7.64, 10.76, 13.89], 0.46, [3.95, 5.7]),
            ],
        ),
        (
            On::Right(9.68),
            &[
                sash(&[4.51, 7.64, 10.76, 13.89], 0.46, [0.65, 2.55]),
                sash(&[4.51, 7.64, 10.76, 13.89], 0.46, [3.95, 5.7]),
            ],
        ),
        (
            On::Back(21.35),
            &[
                hole(Kind::Glazed, &[6.1], 0.45, [0.0, 2.1]),
                sash(&[2.31], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.41), &[sash(&[16.93, 19.88], 0.46, [0.65, 2.55])]),
        (On::Right(8.0), &[sash(&[16.93, 19.88], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.41, 0.1, 8.0, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.14),
            posts: &[
                [0.71, 0.4],
                [1.35, 0.4],
                [3.45, 0.4],
                [5.37, 0.4],
                [7.7, 0.4],
                [0.71, 2.85],
                [7.7, 2.85],
            ],
            rails: &[
                &[[3.65, 0.4], [5.17, 0.4]],
                &[[5.57, 0.4], [7.5, 0.4]],
                &[[0.71, 0.6], [0.71, 2.65]],
                &[[7.7, 0.6], [7.7, 2.65]],
            ],
            steps: &[([2.4, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.3, 21.35, 6.9, 22.45],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.1, 22.45], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.4, -1.4], [2.4, -11.55]], 1.4)],
        coolers: &[[-0.5, 13.2]],
        trees: &[
            [-957.5, 1196.5, 7.0, 24.6],
            [-949.5, 1201.0, 7.0, 22.1],
            [-936.0, 1187.0, 3.0, 13.4],
            [-937.0, 1195.0, 6.5, 8.7],
        ],
        lot: &[[-932.1, 1183.8], [-982.5, 1184.7], [-982.2, 1203.6], [-932.1, 1201.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
