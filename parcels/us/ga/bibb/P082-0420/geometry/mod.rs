//! 1607 Coleman Avenue: a house of two storeys with many gables at the corner of Linden Avenue.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0420"],
    address: "1607 Coleman Ave",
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

crate::home_detail!(Vec2::new(-1379.5, 1558.2));

pub static HOME: Home = Home {
    at: [-1385.33, 1567.27, -0.7],
    floor: 36.33,
    coat: Coat {
        wall: C(0xe6dfca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x707376),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.7, 8.6, 12.0], 7.2, 0.35, Crown::Deep(10.9)),
        Part::new([8.6, 6.3, 12.7, 12.0], 6.9, 0.35, Crown::Wide(9.2)),
        Part::new([0.0, 12.0, 11.2, 16.2], 3.28, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 16.2, 4.65, 20.1], 2.72, 0.35, Crown::Shed(On::Right(0.0), 4.48)),
    ],
    walls: &[
        (
            On::Front(1.7),
            &[
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
                sash(&[1.43, 4.3], 0.46, [0.65, 2.75]),
                sash(&[4.3], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Back(12.0),
            &[
                sash(&[1.43, 4.3, 7.17], 0.46, [4.35, 6.3]),
                sash(&[4.3], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.42, 6.85, 10.28], 0.46, [0.65, 2.75]),
                sash(&[3.42, 6.85, 10.28], 0.46, [4.35, 6.3]),
            ],
        ),
        (On::Right(8.6), &[sash(&[3.9], 0.46, [0.65, 2.75])]),
        (On::Front(6.3), &[sash(&[10.65], 0.46, [0.65, 2.75])]),
        (
            On::Back(12.0),
            &[sash(&[11.95], 0.46, [0.65, 2.75]), sash(&[10.65], 0.46, [4.2, 6.15])],
        ),
        (On::Left(8.6), &[sash(&[9.15], 0.36, [7.25, 8.16])]),
        (
            On::Right(12.7),
            &[
                sash(&[7.72, 10.57], 0.46, [0.65, 2.75]),
                sash(&[7.72, 10.57], 0.46, [4.2, 6.15]),
                sash(&[9.15], 0.36, [7.25, 8.16]),
            ],
        ),
        (On::Back(16.2), &[sash(&[6.25, 9.55], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[14.1], 0.46, [0.65, 2.55])]),
        (On::Right(11.2), &[sash(&[14.1], 0.46, [0.65, 2.55])]),
        (
            On::Back(20.1),
            &[
                hole(Kind::Glazed, &[3.49], 0.45, [0.0, 2.1]),
                sash(&[1.16], 0.46, [0.65, 2.37]),
            ],
        ),
        (On::Left(0.0), &[sash(&[18.15], 0.46, [0.65, 2.37])]),
        (On::Right(4.65), &[sash(&[18.15], 0.46, [0.65, 2.37])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 8.6, 1.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[0.3, 0.3], [2.97, 0.3], [5.63, 0.3], [8.3, 0.3], [0.3, 1.6], [8.3, 1.6]],
            rails: &[
                &[[0.5, 0.3], [2.77, 0.3]],
                &[[3.17, 0.3], [5.43, 0.3]],
                &[[0.3, 0.5], [0.3, 1.4]],
                &[[8.3, 0.5], [8.3, 1.4]],
            ],
            steps: &[([7.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.6, 2.6, 12.7, 6.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[8.9, 2.9], [12.4, 2.9], [12.4, 6.2]],
            rails: &[&[[9.1, 2.9], [12.2, 2.9]], &[[12.4, 3.1], [12.4, 6.0]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.69, 20.1, 4.29, 21.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.49, 21.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.2, -1.5], [7.2, -4.65]], 1.4)],
        coolers: &[[13.3, 16.1]],
        lot: &[
            [-1371.2, 1536.0],
            [-1388.6, 1536.1],
            [-1388.2, 1571.3],
            [-1370.6, 1571.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
