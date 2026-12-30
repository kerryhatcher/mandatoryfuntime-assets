//! 1080 Walnut Street: a low house of 1890 in the form of an L under a brown roof with gables, with a large wooden deck behind.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0191"],
    address: "1080 Walnut St",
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
            what: "The brown and grey roofs and the deck",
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

crate::home_detail!(Vec2::new(-910.5, -181.1));

pub static HOME: Home = Home {
    at: [-905.42, -189.76, -179.2],
    floor: 29.70,
    coat: Coat {
        wall: C(0xe0dac8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7c7067),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 3.6, 12.21, 7.0], 3.2, 0.35, Crown::Wide(5.6)),
        Part::new([0.5, 7.0, 8.7, 19.0], 3.2, 0.35, Crown::Deep(5.8)),
        Part::new([0.5, 1.38, 8.3, 3.6], 3.2, 0.35, Crown::Deep(5.6)),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[10.0], 0.48, [0.0, 2.15])]),
        (On::Back(7.0), &[sash(&[10.46], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.5),
            &[sash(&[5.3], 0.46, [0.65, 2.55]), sash(&[5.3], 0.36, [3.55, 4.52])],
        ),
        (
            On::Right(12.21),
            &[sash(&[5.3], 0.46, [0.65, 2.55]), sash(&[5.3], 0.36, [3.55, 4.52])],
        ),
        (On::Front(7.0), &[sash(&[4.6], 0.36, [3.55, 4.63])]),
        (
            On::Back(19.0),
            &[
                hole(Kind::Glazed, &[4.6], 0.45, [0.0, 2.1]),
                sash(&[1.87, 7.33], 0.46, [0.65, 2.55]),
                sash(&[4.6], 0.36, [3.55, 4.63]),
            ],
        ),
        (On::Left(0.5), &[sash(&[8.5, 11.5, 14.5, 17.5], 0.46, [0.65, 2.55])]),
        (On::Right(8.7), &[sash(&[8.5, 11.5, 14.5, 17.5], 0.46, [0.65, 2.55])]),
        (
            On::Front(1.38),
            &[
                sash(&[1.8, 4.4, 7.0], 0.46, [0.65, 2.55]),
                sash(&[4.4], 0.36, [3.55, 4.52]),
            ],
        ),
        (On::Back(3.6), &[sash(&[4.4], 0.36, [3.55, 4.52])]),
        (On::Left(0.5), &[sash(&[2.49], 0.46, [0.65, 2.55])]),
        (On::Right(8.3), &[sash(&[2.49], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [8.3, 1.3, 12.21, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Turned(0.09),
            posts: &[[8.6, 1.6], [11.91, 1.6], [11.91, 3.5]],
            rails: &[&[[11.91, 1.8], [11.91, 3.3]]],
            steps: &[([10.0, 1.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.8, 19.0, 5.4, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.6, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [0.54, 3.06],
        half: [0.5, 0.4],
        top: 7.78,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[10.0, -0.2], [10.0, -14.6]], 1.4)],
        trees: &[[-917.5, -166.0, 3.0, 12.4]],
        lot: &[[-904.5, -196.3], [-922.4, -196.5], [-919.5, -161.8], [-900.6, -161.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
