//! 494 Monroe St: a small bank-like building with brown roofs on the plan of a cross, with lanes for cars under its canopies.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0653"],
    address: "494 Monroe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brown hipped roofs, short square posts, lanes with arrows, bed of red mulch, islands",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-1220.5, 516.1));

pub static HOME: Home = Home {
    at: [-1212.14, 504.70, 164.2],
    floor: 21.92,
    coat: Coat {
        wall: C(0xa0644d),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xefeae0),
        shutter: C(0x2a302e),
        roof: C(0x7d6a58),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([7.4, 0.0, 14.2, 12.8], 3.2, 0.35, Crown::Deep(5.6))],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[10.8], 0.48, [0.0, 2.15]),
                sash(&[9.1, 12.5], 0.46, [0.65, 2.55]),
                sash(&[10.8], 0.36, [3.55, 4.52]),
            ],
        ),
        (
            On::Back(12.8),
            &[
                hole(Kind::Glazed, &[12.5], 0.45, [0.0, 2.1]),
                sash(&[9.1], 0.46, [0.65, 2.55]),
                sash(&[10.8], 0.36, [3.55, 4.52]),
            ],
        ),
        (On::Left(7.4), &[sash(&[1.6, 4.8, 8.0, 11.2], 0.46, [0.65, 2.55])]),
        (On::Right(14.2), &[sash(&[1.6, 4.8, 8.0, 11.2], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [10.0, -1.1, 11.6, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.8, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 3.8, 7.4, 9.8],
            y: [-0.66, 2.9],
            beam: 0.4,
            over: 0.4,
            roof: Crown::Hip(4.6),
            post: Post::Square(0.2),
            posts: &[[0.5, 4.3], [0.5, 9.3]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.2, 3.8, 21.6, 9.8],
            y: [-0.66, 2.9],
            beam: 0.4,
            over: 0.4,
            roof: Crown::Hip(4.6),
            post: Post::Square(0.2),
            posts: &[[21.1, 4.3], [21.1, 9.3]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        beds: &[&[[8.0, -4.4], [13.4, -4.4], [13.4, -1.8], [8.0, -1.8]]],
        paths: &[(Mat::Concrete, &[[10.8, -1.5], [10.8, -2.65]], 1.4)],
        trees: &[
            [-1239.5, 508.5, 2.0, 7.4],
            [-1212.0, 532.0, 2.0, 7.1],
            [-1217.0, 523.3, 1.5, 8.2],
            [-1232.0, 539.5, 2.5, 4.1],
            [-1235.0, 530.5, 2.5, 4.1],
        ],
        lot: &[[-1202.8, 533.2], [-1216.1, 483.5], [-1241.6, 504.0], [-1232.4, 541.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
