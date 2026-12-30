//! 1172 Georgia Avenue: a narrow pale house of 1890 with two storeys, its gable and a porch of its whole width to the avenue.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0579"],
    address: "1172 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale boards, shutters, gable, porch of one storey with columns and steps",
            known: Known::Seen,
            from: "Survey photo of 1987 in a county planning packet",
        },
        Evidence {
            what: "Door of leaded glass between lights: proposed in 2023, drawn as built",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grey roof, two red chimneys, white roof behind",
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

crate::home_detail!(Vec2::new(-902.6, 248.2));

pub static HOME: Home = Home {
    at: [-905.18, 237.05, 144.1],
    floor: 35.17,
    coat: Coat {
        wall: C(0xe6e4da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2b3430),
        roof: C(0x7b7e81),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.65, 3.2, 8.58, 21.2], 6.7, 0.35, Crown::Deep(10.0)),
        Part::new([0.65, 21.2, 8.58, 26.0], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15]),
                sash(&[4.62, 7.26], 0.46, [0.65, 2.55]).shutters(),
                sash(&[4.62], 0.36, [7.05, 8.15]),
            ],
        ),
        (
            On::Back(21.2),
            &[
                sash(&[1.97, 4.62, 7.26], 0.46, [4.1, 5.85]),
                sash(&[4.62], 0.36, [7.05, 8.15]),
            ],
        ),
        (
            On::Left(0.65),
            &[
                sash(&[4.7, 7.7, 10.7, 13.7, 16.7, 19.7], 0.46, [0.65, 2.55]),
                sash(&[4.7, 7.7, 10.7, 13.7, 16.7, 19.7], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Right(8.58),
            &[
                sash(&[4.7, 7.7, 10.7, 13.7, 16.7, 19.7], 0.46, [0.65, 2.55]),
                sash(&[4.7, 7.7, 10.7, 13.7, 16.7, 19.7], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Back(26.0),
            &[
                hole(Kind::Glazed, &[4.62], 0.45, [0.0, 2.1]),
                sash(&[1.97, 7.26], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.65), &[sash(&[22.4, 24.8], 0.46, [0.65, 2.55])]),
        (On::Right(8.58), &[sash(&[22.4, 24.8], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.65, 0.1, 8.58, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.16),
            posts: &[
                [0.95, 0.4],
                [1.55, 0.4],
                [3.65, 0.4],
                [5.84, 0.4],
                [8.28, 0.4],
                [0.95, 3.1],
                [8.28, 3.1],
            ],
            rails: &[
                &[[3.85, 0.4], [5.64, 0.4]],
                &[[6.04, 0.4], [8.08, 0.4]],
                &[[0.95, 0.6], [0.95, 2.9]],
                &[[8.28, 0.6], [8.28, 2.9]],
            ],
            steps: &[([2.6, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.82, 26.0, 5.42, 27.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[3.88, 26.05], [3.88, 27.04], [5.36, 27.04], [5.36, 26.05]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.8, 18.8],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.6, 9.6],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.6, -1.4], [2.6, -4.8]], 1.4)],
        fences: &[(&[[21.9, 5.0], [21.7, 20.0]], 1.6, Fence::Boards)],
        trees: &[
            [-917.5, 256.5, 5.5, 21.2],
            [-901.5, 232.0, 6.0, 13.8],
            [-916.5, 246.5, 3.5, 12.9],
            [-916.5, 264.5, 2.5, 9.2],
            [-888.0, 255.5, 3.5, 8.3],
            [-898.0, 242.5, 2.5, 7.7],
        ],
        lot: &[[-885.6, 259.3], [-901.1, 231.7], [-924.7, 248.4], [-915.7, 269.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
