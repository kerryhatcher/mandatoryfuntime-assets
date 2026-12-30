//! 1447 Forsyth St: a white bungalow used as an office, with a gabled porch and a brick planter.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0365"],
    address: "1447 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White siding, chimneys, gabled porch and planter",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Drive strip and walk",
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

crate::home_detail!(Vec2::new(-1217.8, 815.5));

pub static HOME: Home = Home {
    at: [-1225.76, 824.21, -2.6],
    floor: 19.80,
    coat: Coat {
        wall: C(0xf1efe7),
        boards: Some(0.14),
        base: C(0x777878),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.47, 2.45, 12.3, 16.27], 3.75, 0.35, Crown::Hip(5.75)),
        Part::new([1.25, 16.27, 11.21, 28.74], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[4.11, 7.38, 10.66], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(2.47), &[sash(&[4.18, 7.63, 11.09, 14.54], 0.46, [0.65, 2.75])]),
        (
            On::Right(12.3),
            &[sash(&[4.18, 7.63, 11.09, 14.54], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(28.74),
            &[
                hole(Kind::Glazed, &[6.23], 0.45, [0.0, 2.1]),
                sash(&[2.91, 9.55], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(1.25),
            &[sash(&[17.83, 20.95, 24.06, 27.18], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(11.21),
            &[sash(&[17.83, 20.95, 24.06, 27.18], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.2, 0.0, 7.8, 2.45],
            y: [-0.06, 3.0],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(4.8),
            post: Post::Square(0.23),
            posts: &[[3.5, 0.3], [7.5, 0.3], [3.5, 2.35], [7.5, 2.35]],
            rails: &[&[[3.5, 0.5], [3.5, 2.15]], &[[7.5, 0.5], [7.5, 2.15]]],
            steps: &[([5.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.43, 28.74, 7.03, 29.84],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.23, 29.84], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.97, 8.71],
        half: [0.5, 0.4],
        top: 6.77,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -1.5], [5.6, -5.4]], 1.4)],
        shrubs: &[
            ([9.0, -1.8], 0.68, 0.69, Mat::DarkLeaf),
            ([10.4, -1.8], 0.62, 0.69, Mat::DarkLeaf),
        ],
        trees: &[
            [-1211.0, 799.0, 2.5, 20.8],
            [-1212.5, 802.0, 2.0, 19.0],
            [-1212.5, 811.0, 2.0, 13.3],
            [-1211.5, 818.5, 2.0, 12.7],
            [-1211.5, 815.5, 2.5, 12.0],
        ],
        lot: &[[-1207.7, 829.5], [-1211.4, 794.4], [-1223.7, 795.8], [-1221.0, 830.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
