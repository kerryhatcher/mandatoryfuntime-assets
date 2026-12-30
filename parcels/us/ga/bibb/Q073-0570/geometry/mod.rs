//! 420 College Street: a low stucco house of 1890 with offices in it: a porch of wide piers under a deep white cornice with blocks, two small dormers, and a big gray hipped roof with a skylight.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0570"],
    address: "420 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, porch, cornice with blocks, triple window, tall door, dormers, shrubs, brick steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Tall chimney at the right, drive and wall at the right",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Skylight, flat roof of the porch",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 52 feet, porch of 42 by 12 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-916.4, 285.7));

pub static HOME: Home = Home {
    at: [-932.80, 277.97, 76.9],
    floor: 34.79,
    coat: Coat {
        wall: C(0xcdb7a6),
        boards: None,
        base: C(0xb9a595),
        trim: C(0xf2efe8),
        shutter: C(0x2a302e),
        roof: C(0x77797c),
        door: C(0x3a2420),
    },
    parts: &[
        Part::new([2.5, 4.1, 20.1, 26.4], 3.9, 0.35, Crown::Hip(8.2)),
        Part::new([0.2, 9.6, 2.5, 17.0], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([8.3, 5.0, 10.2, 8.4], 5.95, 0.35, Crown::Hip(6.7)).on(4.3),
        Part::new([12.3, 5.0, 14.2, 8.4], 5.95, 0.35, Crown::Hip(6.7)).on(4.3),
        Part::new([10.8, 17.0, 13.6, 19.0], 9.2, 0.1, Crown::Flat(0.0)).on(7.3),
    ],
    walls: &[
        (On::Front(4.1), &[hole(Kind::Glazed, &[11.3], 0.48, [0.0, 2.15])]),
        (
            On::Back(26.4),
            &[
                hole(Kind::Glazed, &[12.77], 0.45, [0.0, 2.1]),
                sash(&[3.97, 6.9, 9.83, 15.7, 18.63], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Left(2.5),
            &[sash(&[5.45, 8.15, 18.48, 21.65, 24.82], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(20.1),
            &[sash(&[5.69, 8.88, 12.06, 15.25, 18.44, 21.62, 24.81], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Front(9.6), &[sash(&[1.35], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Back(17.0), &[sash(&[1.35], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(0.2),
            &[sash(&[11.45, 15.15], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Front(4.1),
            &[
                sash(&[7.0, 7.8, 8.6], 0.36, [0.6, 2.7]).panes([1, 1]),
                sash(&[14.4], 0.6, [0.5, 2.6]),
                sash(&[3.4, 19.2], 0.46, [0.6, 2.5]),
            ],
        ),
        (
            On::Front(5.0),
            &[sash(&[8.9, 9.6, 12.9, 13.6], 0.3, [4.9, 5.7]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.4, 0.5, 18.2, 4.1],
            y: [-0.06, 2.9],
            beam: 1.1,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.32),
            posts: &[
                [4.7, 0.8],
                [9.1, 0.8],
                [13.5, 0.8],
                [17.9, 0.8],
                [4.7, 4.0],
                [17.9, 4.0],
            ],
            steps: &[([11.3, 0.5], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.97, 26.4, 13.57, 27.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.77, 27.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [18.9, 12.0],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[11.3, -1.0], [11.3, -4.65]], 1.8)],
        walls: &[(&[[-2.6, 20.9], [-2.6, 37.4]], 0.3, 0.6, Mat::Concrete)],
        trees: &[
            [-910.0, 270.0, 4.5, 16.3],
            [-891.5, 283.5, 7.0, 14.2],
            [-922.0, 273.0, 5.1, 12.7],
            [-898.0, 267.0, 2.5, 2.6],
        ],
        lot: &[
            [-892.6, 261.7],
            [-935.9, 276.9],
            [-928.6, 303.4],
            [-884.9, 291.6],
            [-890.8, 269.3],
            [-890.6, 266.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
