//! 1657 Rembert Ave: a deep house of 1890 with a brown-grey roof in hips and gables, a brick walk between white posts and a second porch behind.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0409"],
    address: "1657 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick walk and steps, white posts, roofs, back porch with two white columns, shrubs",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1431.1, 1303.6));

pub static HOME: Home = Home {
    at: [-1436.85, 1312.70, -1.1],
    floor: 29.20,
    coat: Coat {
        wall: C(0xe8e3d5),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8b8175),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.7, 10.8, 17.0], 7.0, 0.35, Crown::Hip(10.6)),
        Part::new([1.15, 17.0, 9.7, 19.8], 3.1, 0.35, Crown::Shed(On::Front(0.0), 3.7)),
        Part::new([1.6, 1.66, 6.4, 8.0], 7.0, 0.35, Crown::Deep(9.9)).on(6.6),
    ],
    walls: &[
        (
            On::Front(1.7),
            &[
                hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15]),
                sash(&[1.8, 5.4, 9.0], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(17.0), &[sash(&[1.8, 5.4, 9.0], 0.46, [4.25, 6.2])]),
        (
            On::Left(0.0),
            &[
                sash(&[3.23, 6.29, 9.35, 12.41, 15.47], 0.46, [0.65, 2.75]),
                sash(&[3.23, 6.29, 9.35, 12.41, 15.47], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(10.8),
            &[
                sash(&[3.23, 6.29, 9.35, 12.41, 15.47], 0.46, [0.65, 2.75]),
                sash(&[3.23, 6.29, 9.35, 12.41, 15.47], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(19.8),
            &[
                hole(Kind::Glazed, &[5.42], 0.45, [0.0, 2.1]),
                sash(&[2.57, 8.27], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(1.15), &[sash(&[18.4], 0.46, [0.65, 2.55])]),
        (On::Right(9.7), &[sash(&[18.4], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [1.0, -0.5, 10.8, 1.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.3, -0.2],
                [4.37, -0.2],
                [5.65, -0.2],
                [7.75, -0.2],
                [10.5, -0.2],
                [1.3, 1.6],
                [10.5, 1.6],
            ],
            rails: &[
                &[[1.5, -0.2], [4.17, -0.2]],
                &[[4.57, -0.2], [5.45, -0.2]],
                &[[7.95, -0.2], [10.3, -0.2]],
                &[[1.3, 0.0], [1.3, 1.4]],
                &[[10.5, 0.0], [10.5, 1.4]],
            ],
            steps: &[([6.7, -0.5], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.62, 19.8, 6.22, 20.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.42, 20.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.0, 4.8],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.7, -1.8], [6.7, -6.0]], 2.4)],
        shrubs: &[
            ([2.2, -1.3], 0.6, 0.9, Mat::DarkLeaf),
            ([3.8, -1.3], 0.6, 0.9, Mat::DarkLeaf),
            ([9.4, -1.3], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1439.5, 1302.5, 4.5, 19.7],
            [-1440.0, 1307.5, 5.5, 16.1],
            [-1424.5, 1308.0, 1.5, 10.2],
        ],
        lot: &[
            [-1421.3, 1277.6],
            [-1440.3, 1277.9],
            [-1440.0, 1314.5],
            [-1420.7, 1314.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
