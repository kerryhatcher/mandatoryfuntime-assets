//! 1026 Walnut Street: a large house of two storeys under a dark roof with a gable in the middle, high above the street behind a car park.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0074"],
    address: "1026 Walnut St",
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
            what: "The dark roof, the car park and its kerb",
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

crate::home_detail!(Vec2::new(-751.1, -167.4));

pub static HOME: Home = Home {
    at: [-741.62, -176.91, -179.5],
    floor: 24.90,
    coat: Coat {
        wall: C(0xcdd2cf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x54575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.75, 2.3, 14.16, 16.28], 6.5, 0.35, Crown::Wide(10.3)),
        Part::new([5.4, 1.0, 10.3, 8.0], 6.52, 0.3, Crown::Deep(9.4)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.3),
            &[
                hole(Kind::Glazed, &[7.8], 0.48, [0.0, 2.15]),
                sash(&[2.43, 5.78, 9.13, 12.48], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(16.28),
            &[
                hole(Kind::Glazed, &[9.13], 0.45, [0.0, 2.1]),
                sash(&[2.43, 5.78, 12.48], 0.46, [0.65, 2.55]),
                sash(&[2.43, 5.78, 9.13, 12.48], 0.46, [4.0, 5.75]),
            ],
        ),
        (
            On::Left(0.75),
            &[
                sash(&[3.7, 6.49, 9.29, 12.09, 14.88], 0.46, [0.65, 2.55]),
                sash(&[3.7, 6.49, 9.29, 12.09, 14.88], 0.46, [4.0, 5.75]),
                sash(&[9.29], 0.36, [6.85, 7.95]),
            ],
        ),
        (
            On::Right(14.16),
            &[
                sash(&[3.7, 6.49, 9.29, 12.09, 14.88], 0.46, [0.65, 2.55]),
                sash(&[3.7, 6.49, 9.29, 12.09, 14.88], 0.46, [4.0, 5.75]),
                sash(&[9.29], 0.36, [6.85, 7.95]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [0.55, 0.0, 14.8, 2.3],
        y: [-0.06, 2.65],
        beam: 0.35,
        over: 0.35,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.14),
        posts: &[
            [0.85, 0.3],
            [3.58, 0.3],
            [6.31, 0.3],
            [9.04, 0.3],
            [11.77, 0.3],
            [14.5, 0.3],
            [0.85, 2.2],
            [14.5, 2.2],
        ],
        rails: &[
            &[[1.05, 0.3], [3.38, 0.3]],
            &[[3.78, 0.3], [6.11, 0.3]],
            &[[9.24, 0.3], [11.57, 0.3]],
            &[[11.97, 0.3], [14.3, 0.3]],
            &[[0.85, 0.5], [0.85, 2.0]],
            &[[14.5, 0.5], [14.5, 2.0]],
        ],
        steps: &[([7.8, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[[-1.4, -13.0], [13.5, -13.0], [13.5, -2.6], [-1.4, -2.6]],
        )],
        paths: &[(Mat::Concrete, &[[7.8, -1.5], [7.8, -19.73]], 1.4)],
        trees: &[[-748.0, -195.5, 5.0, 12.9]],
        lot: &[[-744.7, -196.8], [-753.0, -196.8], [-752.1, -156.5], [-744.8, -156.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
