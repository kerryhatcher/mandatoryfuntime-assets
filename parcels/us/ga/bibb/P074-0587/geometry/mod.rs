//! 1205 Adams St: a long low house of 1870 with cross gables and a wing behind, with brick steps between two round planters.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0587"],
    address: "1205 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The garage behind the house is of this lot: the drive from Adams Street leads to it",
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
    also: &[Vec2::new(-1322.4, 1450.7)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1304.3, 1442.5));

pub static HOME: Home = Home {
    at: [-1293.27, 1451.30, -91.1],
    floor: 33.77,
    coat: Coat {
        wall: C(0xe5e1d4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8b8b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.3, 2.2, 13.6, 16.7], 3.48, 0.02, Crown::Bare),
        Part::new([0.3, 0.0, 4.4, 2.2], 3.48, 0.02, Crown::Bare),
        Part::new([9.0, 0.0, 13.6, 2.2], 3.48, 0.02, Crown::Bare),
        Part::new([0.3, 0.0, 13.6, 16.7], 3.5, 0.35, Crown::Wide(6.4)).on(3.1),
        Part::new([7.0, 16.7, 13.9, 25.6], 3.1, 0.35, Crown::Deep(5.0)),
        Part::new([13.6, 1.8, 16.2, 7.5], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([-1.96, 25.28, 3.35, 32.54], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (On::Back(16.7), &[sash(&[1.95, 5.25], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.3),
            &[sash(&[3.65, 6.55, 9.45, 12.35, 15.25], 0.46, [0.65, 2.75])],
        ),
        (On::Right(13.6), &[sash(&[8.95, 12.05, 15.15], 0.46, [0.65, 2.75])]),
        (On::Front(0.0), &[sash(&[2.35], 0.46, [0.65, 2.75])]),
        (On::Left(0.3), &[sash(&[1.1], 0.46, [0.65, 2.75])]),
        (On::Right(4.4), &[sash(&[1.1], 0.46, [0.65, 2.75])]),
        (On::Front(0.0), &[sash(&[11.3], 0.46, [0.65, 2.75])]),
        (On::Left(9.0), &[sash(&[1.1], 0.46, [0.65, 2.75])]),
        (On::Right(13.6), &[sash(&[0.8], 0.46, [0.65, 2.75])]),
        (
            On::Back(25.6),
            &[
                hole(Kind::Glazed, &[12.18], 0.45, [0.0, 2.1]),
                sash(&[8.72], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(7.0), &[sash(&[18.18, 21.15, 24.12], 0.46, [0.65, 2.55])]),
        (On::Right(13.9), &[sash(&[18.18, 21.15, 24.12], 0.46, [0.65, 2.55])]),
        (On::Front(1.8), &[sash(&[14.9], 0.46, [0.65, 2.75])]),
        (On::Back(7.5), &[sash(&[14.9], 0.46, [0.65, 2.75])]),
        (On::Right(16.2), &[sash(&[3.23, 6.08], 0.46, [0.65, 2.75])]),
        (On::Front(25.28), &[hole(Kind::Garage, &[0.7], 1.25, [-1.1, 1.05])]),
        (On::Left(0.3), &[sash(&[8.35], 0.36, [3.85, 4.95])]),
        (On::Right(13.6), &[sash(&[8.35], 0.36, [3.85, 4.95])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, 0.0, 9.0, 2.2],
            y: [-0.06, 3.1],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[4.7, 0.3], [8.7, 0.3]],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.38, 25.6, 12.98, 26.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.18, 26.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.6, -1.5], [6.6, -24.4]], 1.4)],
        trees: &[[-1281.5, 1440.5, 7.0, 22.3]],
        lot: &[
            [-1275.7, 1434.5],
            [-1323.2, 1434.7],
            [-1323.0, 1453.0],
            [-1275.4, 1452.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
