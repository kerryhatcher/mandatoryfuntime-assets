//! 1435 Forsyth St: a teal cottage with two front gables over brick steps and a white porch.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0366"],
    address: "1435 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Paired posts, gables and brick steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2024",
        },
        Evidence {
            what: "White chimney, narrow drive and walk",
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

crate::home_detail!(Vec2::new(-1204.9, 812.6));

pub static HOME: Home = Home {
    at: [-1209.97, 823.00, -2.6],
    floor: 20.41,
    coat: Coat {
        wall: C(0x36776e),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.0, 2.84, 8.22, 22.22], 3.75, 0.35, Crown::Hip(5.95)),
        Part::new([8.22, 5.25, 9.5, 13.75], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([1.0, 2.84, 4.55, 8.0], 3.75, 0.24, Crown::Deep(5.45)).on(3.5),
        Part::new([4.55, 2.84, 8.22, 9.0], 3.75, 0.24, Crown::Deep(5.84)).on(3.5),
    ],
    walls: &[
        (
            On::Front(2.84),
            &[
                hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15]),
                sash(&[2.81], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(22.22),
            &[
                hole(Kind::Glazed, &[6.42], 0.45, [0.0, 2.1]),
                sash(&[2.81], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.0),
            &[sash(&[4.46, 7.68, 10.91, 14.14, 17.38, 20.6], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(8.22),
            &[sash(&[3.94, 15.07, 17.93, 20.79], 0.46, [0.65, 2.75])],
        ),
        (On::Front(5.25), &[sash(&[8.86], 0.46, [0.65, 2.75])]),
        (On::Back(13.75), &[sash(&[8.86], 0.46, [0.65, 2.75])]),
        (On::Right(9.5), &[sash(&[6.67, 9.5, 12.33], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [3.47, 0.0, 8.57, 2.84],
            y: [-0.06, 2.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.105),
            posts: &[
                [3.77, 0.3],
                [4.95, 0.3],
                [7.05, 0.3],
                [8.27, 0.3],
                [3.77, 2.74],
                [8.27, 2.74],
            ],
            rails: &[
                &[[3.97, 0.3], [4.75, 0.3]],
                &[[7.25, 0.3], [8.07, 0.3]],
                &[[3.77, 0.5], [3.77, 2.54]],
                &[[8.27, 0.5], [8.27, 2.54]],
            ],
            steps: &[([6.0, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.62, 22.22, 7.22, 23.32],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.42, 23.32], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        fences: &[(&[[-0.1, 1.5], [-0.2, -4.5]], 1.0, Fence::Picket)],
        paths: &[(Mat::RedPaver, &[[6.0, -1.5], [6.0, -6.65]], 1.4)],
        shrubs: &[
            ([7.7, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([9.9, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 0.83, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 0.82, Mat::DarkLeaf),
        ],
        coolers: &[[9.3, 17.8], [9.1, 16.2]],
        trees: &[
            [-1208.0, 794.5, 3.5, 20.4],
            [-1199.5, 807.5, 1.5, 7.1],
            [-1208.0, 822.5, 1.5, 9.7],
        ],
        lot: &[
            [-1196.4, 826.2],
            [-1200.0, 793.2],
            [-1211.4, 794.4],
            [-1207.7, 829.5],
            [-1195.9, 829.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
