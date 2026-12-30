//! 955 Walnut Street: a low house of about 1950 under a hip roof on the slope above the Slate House.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0614"],
    address: "955 Walnut St",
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

crate::home_detail!(Vec2::new(-611.8, -236.7));

pub static HOME: Home = Home {
    at: [-617.61, -227.42, 2.7],
    floor: 10.90,
    coat: Coat {
        wall: C(0xd9d6cb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x808284),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 2.25, 11.65, 18.0], 2.9, 0.35, Crown::Hip(5.3)),
        Part::new([7.82, 0.0, 11.65, 2.25], 2.9, 0.35, Crown::Deep(3.7)),
        Part::new([0.2, 0.17, 3.96, 2.25], 2.9, 0.35, Crown::Deep(3.7)),
    ],
    walls: &[
        (On::Front(2.25), &[hole(Kind::Glazed, &[5.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.0),
            &[
                hole(Kind::Glazed, &[7.36], 0.45, [0.0, 2.1]),
                sash(&[1.63, 4.49, 10.22], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.2),
            &[sash(&[3.83, 6.97, 10.12, 13.28, 16.43], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(11.65),
            &[sash(&[3.83, 6.97, 10.12, 13.28, 16.43], 0.46, [0.65, 2.55])],
        ),
        (On::Front(0.0), &[sash(&[9.73], 0.46, [0.65, 2.55])]),
        (On::Left(7.82), &[sash(&[1.12], 0.46, [0.65, 2.55])]),
        (On::Right(11.65), &[sash(&[1.12], 0.46, [0.65, 2.55])]),
        (On::Front(0.17), &[sash(&[2.08], 0.46, [0.65, 2.55])]),
        (On::Left(0.2), &[sash(&[1.21], 0.46, [0.65, 2.55])]),
        (On::Right(3.96), &[sash(&[1.21], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [3.96, 0.3, 7.82, 2.25],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(3.9),
            post: Post::Square(0.11),
            posts: &[[4.26, 0.6], [7.52, 0.6]],
            steps: &[([5.9, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.56, 18.0, 8.16, 19.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.36, 19.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.9, -1.2], [5.9, -8.1]], 1.4)],
        shrubs: &[
            ([8.8, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([11.0, -1.1], 0.5, 1.37, Mat::DarkLeaf),
        ],
        trees: &[[-617.5, -257.0, 5.5, 12.5], [-607.5, -256.5, 2.0, 11.3]],
        lot: &[[-605.6, -261.9], [-620.4, -262.0], [-621.6, -225.9], [-605.5, -225.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
