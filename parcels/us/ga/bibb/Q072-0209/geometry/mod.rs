//! 1001 Walnut Street: a house of two storeys under a dark hip roof with gables, at the corner of Franklin Street, now two flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0209"],
    address: "1001 Walnut St",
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

crate::home_detail!(Vec2::new(-702.1, -239.1));

pub static HOME: Home = Home {
    at: [-707.45, -231.10, 0.3],
    floor: 14.92,
    coat: Coat {
        wall: C(0xd5cfbf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d5054),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 2.1, 10.86, 14.25], 6.6, 0.35, Crown::Hip(10.0)),
        Part::new([3.4, 1.9, 7.4, 8.0], 6.6, 0.3, Crown::Deep(9.6)),
    ],
    walls: &[
        (
            On::Front(2.1),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[9.07], 0.46, [0.65, 2.55]),
                sash(&[9.62], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Front(1.9),
            &[sash(&[5.48], 0.46, [0.65, 2.55]), sash(&[6.79], 0.46, [4.05, 5.8])],
        ),
        (
            On::Back(14.25),
            &[
                hole(Kind::Glazed, &[5.48], 0.45, [0.0, 2.1]),
                sash(&[1.89, 9.07], 0.46, [0.65, 2.55]),
                sash(&[1.89, 5.48, 9.07], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[3.62, 6.66, 9.69, 12.73], 0.46, [0.65, 2.55]),
                sash(&[3.62, 6.66, 9.69, 12.73], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(10.86),
            &[
                sash(&[3.62, 6.66, 9.69, 12.73], 0.46, [0.65, 2.55]),
                sash(&[3.62, 6.66, 9.69, 12.73], 0.46, [4.05, 5.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.0, 5.92, 2.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.7),
            post: Post::Doric(0.13),
            posts: &[
                [0.4, 0.3],
                [1.95, 0.3],
                [4.05, 0.3],
                [5.62, 0.3],
                [0.4, 2.0],
                [5.62, 2.0],
            ],
            rails: &[
                &[[0.6, 0.3], [1.75, 0.3]],
                &[[4.25, 0.3], [5.42, 0.3]],
                &[[0.4, 0.5], [0.4, 1.8]],
                &[[5.62, 0.5], [5.62, 1.8]],
            ],
            steps: &[([3.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.68, 14.25, 6.28, 15.35],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.48, 15.35], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.9, 5.5],
        half: [0.5, 0.4],
        top: 11.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -1.5], [3.0, -11.15]], 1.4)],
        trees: &[[-702.5, -227.0, 3.5, 16.2]],
        lot: &[[-699.7, -253.3], [-711.5, -253.8], [-711.0, -226.1], [-698.8, -226.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
