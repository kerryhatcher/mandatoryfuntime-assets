//! 970 Walnut Street: a wide low house of 1920 under a broad brown hip roof, which also stands on the lot of 982, with curved brick walks in front.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0066"],
    address: "970 Walnut St",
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
            what: "The curved brick walks, the clipped hedge, the ring in the lawn and the white landing with steps behind",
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

crate::home_detail!(Vec2::new(-649.2, -180.4));

pub static HOME: Home = Home {
    at: [-640.85, -190.44, 178.8],
    floor: 12.09,
    coat: Coat {
        wall: C(0xdcd2b8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x9a7a62),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.52, 2.6, 17.0, 18.2], 2.8, 0.35, Crown::Hip(7.0))],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[8.7], 0.48, [0.0, 2.15]),
                sash(&[2.17, 5.46, 12.06, 15.35], 0.46, [0.65, 2.45]),
            ],
        ),
        (
            On::Back(18.2),
            &[
                hole(Kind::Glazed, &[8.76], 0.45, [0.0, 2.1]),
                sash(&[2.17, 5.46, 12.06, 15.35], 0.46, [0.65, 2.45]),
            ],
        ),
        (
            On::Left(0.52),
            &[sash(&[4.16, 7.28, 10.4, 13.52, 16.64], 0.46, [0.65, 2.45])],
        ),
        (
            On::Right(17.0),
            &[sash(&[4.16, 7.28, 10.4, 13.52, 16.64], 0.46, [0.65, 2.45])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.0, 0.3, 13.5, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.3),
            post: Post::Square(0.16),
            posts: &[
                [4.3, 0.6],
                [7.27, 0.6],
                [10.23, 0.6],
                [13.2, 0.6],
                [4.3, 2.5],
                [13.2, 2.5],
            ],
            rails: &[
                &[[4.5, 0.6], [7.07, 0.6]],
                &[[10.43, 0.6], [13.0, 0.6]],
                &[[4.3, 0.8], [4.3, 2.3]],
                &[[13.2, 0.8], [13.2, 2.3]],
            ],
            steps: &[([8.7, 0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.96, 18.2, 9.56, 19.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.76, 19.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [15.9, 3.8],
        half: [0.5, 0.4],
        top: 9.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[
            (
                Mat::RedPaver,
                &[
                    [-2.5, -4.6],
                    [3.0, -4.2],
                    [8.0, -2.9],
                    [8.0, -1.6],
                    [3.0, -2.9],
                    [-2.5, -3.3],
                ],
            ),
            (Mat::RedPaver, &[[9.4, -1.6], [9.4, -9.5], [10.9, -9.5], [10.9, -1.6]]),
        ],
        paths: &[(Mat::RedPaver, &[[8.7, -1.2], [8.7, -14.1]], 1.4)],
        trees: &[[-633.0, -169.0, 7.0, 15.7]],
        lot: &[[-631.7, -195.6], [-647.7, -196.1], [-646.8, -164.1], [-631.5, -160.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
