//! 1001 College Street: a house of two storeys with a white porch that curves round its left corner, at the crossing by the railway bridge.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0485"],
    address: "1001 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale grey boards, white trim, porch with round white columns and rail that curves at the corner, dark door, brick base and steps, low brick wall at the pavement, clipped shrubs, mailbox",
            known: Known::Seen,
            from: "Photos of 2023 in a county planning packet",
        },
        Evidence {
            what: "Brown roof and white porch roof",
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

crate::home_detail!(Vec2::new(-1022.9, 1123.1));

pub static HOME: Home = Home {
    at: [-1014.51, 1129.69, -89.5],
    floor: 33.81,
    coat: Coat {
        wall: C(0xd2d1c8),
        boards: Some(0.14),
        base: C(0x8e4a3b),
        trim: C(0xf5f5f1),
        shutter: C(0x2a302e),
        roof: C(0x8d6c55),
        door: C(0x2a2624),
    },
    parts: &[
        Part::new([2.68, 2.6, 11.24, 17.15], 6.7, 0.35, Crown::Hip(9.6)),
        Part::new([2.68, 17.15, 11.24, 20.79], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.4)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[8.6], 0.48, [0.0, 2.15]),
                sash(&[4.11, 6.96, 9.81], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(2.68),
            &[
                sash(&[4.05, 6.96, 9.88, 12.78, 15.69], 0.46, [0.65, 2.55]),
                sash(&[8.69, 12.08, 15.46], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Right(11.24),
            &[
                sash(&[4.05, 6.96, 9.88, 12.78, 15.69], 0.46, [0.65, 2.55]),
                sash(&[4.05, 6.96, 9.88, 12.78, 15.69], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Back(20.79),
            &[
                hole(Kind::Glazed, &[6.96], 0.45, [0.0, 2.1]),
                sash(&[4.11, 9.81], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.68), &[sash(&[18.97], 0.46, [0.65, 2.55])]),
        (On::Right(11.24), &[sash(&[18.97], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.9, 0.1, 11.24, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [1.2, 0.4],
                [3.64, 0.4],
                [6.07, 0.4],
                [7.55, 0.4],
                [9.65, 0.4],
                [10.94, 0.4],
                [1.2, 2.5],
                [10.94, 2.5],
            ],
            rails: &[
                &[[1.4, 0.4], [3.43, 0.4]],
                &[[3.84, 0.4], [5.87, 0.4]],
                &[[6.27, 0.4], [7.35, 0.4]],
                &[[9.85, 0.4], [10.74, 0.4]],
                &[[1.2, 0.6], [1.2, 2.3]],
                &[[10.94, 0.6], [10.94, 2.3]],
            ],
            steps: &[([8.6, 0.1], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.62, 2.6, 2.68, 7.03],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[0.92, 2.9], [0.92, 6.93], [2.38, 6.73]],
            rails: &[&[[0.92, 3.1], [0.92, 6.73]], &[[1.12, 6.73], [2.18, 6.73]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.16, 20.79, 7.76, 21.89],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.96, 21.89], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.6, -1.4], [8.6, -4.05]], 1.4)],
        shrubs: &[
            ([3.4, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([5.0, -0.9], 0.5, 0.8, Mat::DarkLeaf),
            ([6.6, -0.9], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[[-1025.5, 1115.0, 5.8, 18.0]],
        lot: &[
            [-1012.1, 1114.9],
            [-1049.2, 1115.1],
            [-1048.6, 1130.8],
            [-1016.2, 1130.0],
            [-1011.6, 1129.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
