//! 1555 Oglethorpe St: a house of 1940 with a hip roof, a small hood over its door and clipped round shrubs along its front.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0352"],
    address: "1555 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Hip roof, hood, stack, round shrubs, walk, white roof of the shed",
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
    also: &[Vec2::new(-1314.2, 1223.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1316.7, 1235.8));

pub static HOME: Home = Home {
    at: [-1323.97, 1245.09, -0.3],
    floor: 27.56,
    coat: Coat {
        wall: C(0x9b5a48),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7d8082),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 1.2, 12.8, 17.0], 4.6, 0.35, Crown::Hip(7.3)),
        Part::new([6.81, 19.22, 12.35, 25.74], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.2),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.21, 5.24, 8.26, 11.29], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (
            On::Back(17.0),
            &[
                hole(Kind::Glazed, &[8.26], 0.45, [0.0, 2.1]),
                sash(&[2.21, 5.24, 11.29], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.7),
            &[sash(&[2.78, 5.94, 9.1, 12.26, 15.42], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Right(12.8),
            &[sash(&[2.78, 5.94, 9.1, 12.26, 15.42], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (On::Front(19.22), &[hole(Kind::Garage, &[9.58], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [4.7, -0.3, 8.6, 1.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[5.0, 0.0], [8.3, 0.0], [5.0, 1.1], [8.3, 1.1]],
            rails: &[&[[5.0, 0.2], [5.0, 0.9]], &[[8.3, 0.2], [8.3, 0.9]]],
            steps: &[([6.6, -0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.46, 17.0, 9.06, 18.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[7.52, 17.05], [7.52, 18.04], [9.00, 18.04], [9.00, 17.05]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.9, 9.0],
        half: [0.5, 0.4],
        top: 8.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.6, -1.8], [6.6, -7.7]], 1.4)],
        shrubs: &[
            ([1.6, 0.2], 0.6, 1.0, Mat::DarkLeaf),
            ([3.2, 0.2], 0.6, 1.0, Mat::DarkLeaf),
            ([9.8, 0.2], 0.6, 1.0, Mat::DarkLeaf),
            ([11.3, 0.2], 0.6, 1.0, Mat::DarkLeaf),
        ],
        fences: &[(&[[-0.0, 37.1], [-0.1, 18.1]], 1.6, Fence::Iron)],
        trees: &[
            [-1320.0, 1213.0, 4.5, 21.2],
            [-1324.0, 1210.0, 5.5, 21.0],
            [-1322.5, 1221.5, 2.5, 19.1],
        ],
        lot: &[
            [-1309.6, 1204.8],
            [-1324.9, 1205.1],
            [-1324.2, 1246.8],
            [-1308.8, 1246.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
