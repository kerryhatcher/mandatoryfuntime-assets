//! 1385 Forsyth St: a gray house with a low dormer and white columns beneath a broad hipped roof.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0333"],
    address: "1385 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dormer, awnings and porch",
            known: Known::Seen,
            from: "Photo of the county assessor without a date",
        },
        Evidence {
            what: "Drive on the east side",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Unseen openings, exact post spacing, planting sizes and hidden roof junctions",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1135.7, 810.6));

pub static HOME: Home = Home {
    at: [-1138.78, 822.78, -13.6],
    floor: 24.49,
    coat: Coat {
        wall: C(0x969c9e),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 3.1, 10.38, 23.64], 3.93, 0.02, Crown::Bare),
        Part::new([0.0, 0.0, 10.38, 23.64], 3.95, 0.35, Crown::Hip(6.65)).on(3.55),
        Part::new([3.8, 3.6, 6.7, 7.0], 5.25, 0.2, Crown::Deep(6.07)).on(4.05),
    ],
    walls: &[
        (
            On::Front(3.1),
            &[
                hole(Kind::Glazed, &[4.1], 0.48, [0.0, 2.15]),
                sash(&[1.73, 8.65], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(23.64),
            &[
                hole(Kind::Glazed, &[5.19], 0.45, [0.0, 2.1]),
                sash(&[1.73, 8.65], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.57, 7.5, 10.44, 13.37, 16.3, 19.24, 22.17], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(10.38),
            &[sash(&[4.57, 7.5, 10.44, 13.37, 16.3, 19.24, 22.17], 0.46, [0.65, 2.75])],
        ),
        (On::Front(3.6), &[sash(&[5.25], 0.4, [4.38, 5.15]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 10.38, 3.1],
            y: [-0.06, 3.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[
                [0.3, 0.3],
                [2.74, 0.3],
                [5.19, 0.3],
                [7.63, 0.3],
                [10.08, 0.3],
                [0.3, 3.0],
                [10.08, 3.0],
            ],
            rails: &[
                &[[0.5, 0.3], [2.54, 0.3]],
                &[[5.39, 0.3], [7.43, 0.3]],
                &[[7.83, 0.3], [9.88, 0.3]],
                &[[0.3, 0.5], [0.3, 2.8]],
                &[[10.08, 0.5], [10.08, 2.8]],
            ],
            steps: &[([4.1, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.39, 23.64, 5.99, 24.74],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.19, 24.74], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.1, -1.5], [4.1, -7.4]], 1.4)],
        shrubs: &[
            ([9.9, -2.2], 0.5, 0.6, Mat::DarkLeaf),
            ([11.0, -1.1], 0.5, 0.6, Mat::DarkLeaf),
            ([9.9, -1.1], 0.5, 0.65, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 0.6, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 0.6, Mat::DarkLeaf),
            ([6.6, -1.1], 0.5, 0.62, Mat::DarkLeaf),
            ([8.8, -2.2], 0.5, 0.6, Mat::DarkLeaf),
        ],
        trees: &[[-1134.0, 795.5, 4.0, 21.8]],
        lot: &[[-1132.0, 792.1], [-1145.4, 796.0], [-1136.6, 827.1], [-1123.2, 826.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
