//! 1021 College Street: a cream Victorian house of two storeys with black shutters, a bracketed porch and a garage at the back.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0483"],
    address: "1021 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream-white boards, black shutters, gable, porch with sawn brackets and turned balusters, dark door, brick chimney and base, box bay at the south side, garage for two cars to the alley, low walls beside the alley",
            known: Known::Seen,
            from: "Photos of 2023 and 2025 in county planning packets",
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

crate::home_detail!(Vec2::new(-1025.9, 1155.3));

pub static HOME: Home = Home {
    at: [-1016.76, 1160.74, -88.9],
    floor: 34.48,
    coat: Coat {
        wall: C(0xf0ecdc),
        boards: Some(0.14),
        base: C(0x8e4a3b),
        trim: C(0xf7f5ee),
        shutter: C(0x1f2124),
        roof: C(0x54575b),
        door: C(0x2a2523),
    },
    parts: &[
        Part::new([0.1, 1.21, 5.6, 11.16], 7.4, 0.35, Crown::Deep(10.6)).brackets(),
        Part::new([5.6, 2.9, 12.96, 11.5], 7.4, 0.35, Crown::Wide(10.4)).brackets(),
        Part::new([0.89, 11.16, 10.24, 24.0], 3.4, 0.35, Crown::Deep(5.8)),
    ],
    walls: &[
        (
            On::Front(1.21),
            &[
                sash(&[1.48, 4.22], 0.46, [0.65, 2.75]).shutters(),
                sash(&[1.48, 4.22], 0.46, [4.45, 6.4]).shutters(),
                sash(&[2.85], 0.36, [7.75, 8.85]),
            ],
        ),
        (
            On::Back(11.16),
            &[
                sash(&[1.48, 4.22], 0.46, [4.45, 6.4]),
                sash(&[2.85], 0.36, [7.75, 8.85]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[2.87, 6.18, 9.5], 0.46, [0.65, 2.75]),
                sash(&[2.87, 6.18, 9.5], 0.46, [4.45, 6.4]),
            ],
        ),
        (On::Right(5.6), &[sash(&[2.01], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[11.12], 0.46, [0.65, 2.75]).shutters(),
            ],
        ),
        (
            On::Back(11.5),
            &[
                sash(&[11.58], 0.46, [0.65, 2.75]),
                sash(&[7.44, 11.12], 0.46, [4.45, 6.4]),
            ],
        ),
        (On::Left(5.6), &[sash(&[7.2], 0.36, [7.75, 8.85])]),
        (
            On::Right(12.96),
            &[
                sash(&[4.33, 7.2, 10.07], 0.46, [0.65, 2.75]),
                sash(&[4.33, 7.2, 10.07], 0.46, [4.45, 6.4]),
                sash(&[7.2], 0.36, [7.75, 8.85]),
            ],
        ),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[5.56], 0.45, [0.0, 2.1]),
                sash(&[2.45, 8.68], 0.46, [0.65, 2.75]),
                sash(&[5.57], 0.36, [3.75, 4.72]),
            ],
        ),
        (
            On::Left(0.89),
            &[sash(&[12.77, 15.97, 19.19, 22.39], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(10.24),
            &[sash(&[12.94, 16.1, 19.26, 22.42], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.6, 0.3, 12.9, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[5.9, 0.6], [9.25, 0.6], [12.6, 0.6], [12.6, 2.8]],
            rails: &[&[[9.45, 0.6], [12.4, 0.6]], &[[12.6, 0.8], [12.6, 2.6]]],
            steps: &[([7.0, 0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.76, 24.0, 6.36, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.56, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.5, 10.1],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.8, 6.0],
            half: [0.5, 0.4],
            top: 11.5,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.0, -1.2], [7.0, -9.1]], 1.4)],
        trees: &[[-1042.0, 1147.5, 6.5, 19.8], [-1034.5, 1148.0, 2.0, 19.9]],
        lot: &[
            [-1015.9, 1145.8],
            [-1048.8, 1146.6],
            [-1048.5, 1161.8],
            [-1015.8, 1160.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
