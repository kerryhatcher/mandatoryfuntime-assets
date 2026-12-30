//! 1657 Coleman Avenue: a house of 2001 of one storey, with a wide front gable over its porch.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0567"],
    address: "1657 Coleman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale siding, front gable with a round vent, porch with white columns and rail, steps, windows with black shutters, door and shrubs",
            known: Known::Seen,
            from: "Photo in a packet of the design review of 2026; the brick and metal fence in it is a drawing of what was asked for, so it is left out",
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

crate::home_detail!(Vec2::new(-1430.6, 1558.5));

pub static HOME: Home = Home {
    at: [-1437.90, 1567.34, 0.1],
    floor: 39.30,
    coat: Coat {
        wall: C(0xe2e3e2),
        boards: Some(0.12),
        base: C(0xc9c7c0),
        trim: C(0xf4f4f1),
        shutter: C(0x1d2024),
        roof: C(0x787a7d),
        door: C(0x202226),
    },
    parts: &[
        Part::new([0.0, 2.3, 15.3, 13.7], 3.0, 0.35, Crown::Hip(7.6)),
        Part::new([7.9, 13.7, 15.3, 21.2], 3.0, 0.35, Crown::Deep(5.8)),
    ],
    walls: &[
        (
            On::Front(2.3),
            &[
                hole(Kind::Glazed, &[8.7], 0.48, [0.0, 2.15]),
                sash(&[1.53, 4.59, 10.71, 13.77], 0.46, [0.65, 2.55]).shutters(),
            ],
        ),
        (On::Back(13.7), &[sash(&[1.3, 3.9, 6.5], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[3.72, 6.57, 9.42, 12.27], 0.46, [0.65, 2.55])]),
        (On::Right(15.3), &[sash(&[3.72, 6.57, 9.42, 12.27], 0.46, [0.65, 2.55])]),
        (On::Front(13.7), &[sash(&[11.6], 0.36, [3.35, 4.45])]),
        (
            On::Back(21.2),
            &[
                hole(Kind::Glazed, &[13.45], 0.45, [0.0, 2.1]),
                sash(&[9.75], 0.46, [0.65, 2.55]),
                sash(&[11.6], 0.36, [3.35, 4.45]),
            ],
        ),
        (On::Left(7.9), &[sash(&[15.57, 19.32], 0.46, [0.65, 2.55])]),
        (On::Right(15.3), &[sash(&[15.57, 19.32], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [3.7, 0.0, 11.6, 2.3],
            y: [-0.06, 2.42],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(6.2),
            post: Post::Square(0.1),
            posts: &[
                [4.0, 0.3],
                [6.43, 0.3],
                [7.65, 0.3],
                [9.75, 0.3],
                [11.3, 0.3],
                [4.0, 2.2],
                [11.3, 2.2],
            ],
            rails: &[
                &[[4.2, 0.3], [6.23, 0.3]],
                &[[6.63, 0.3], [7.45, 0.3]],
                &[[9.95, 0.3], [11.1, 0.3]],
                &[[4.0, 0.5], [4.0, 2.0]],
                &[[11.3, 0.5], [11.3, 2.0]],
            ],
            steps: &[([8.7, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.65, 21.2, 14.25, 22.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.45, 22.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[3.4, 22.4], [13.8, 22.4], [13.8, 30.2], [3.4, 30.2]])],
        paths: &[(Mat::Concrete, &[[8.7, -1.5], [8.7, -5.15]], 1.4)],
        shrubs: &[
            ([1.0, 1.2], 0.55, 1.0, Mat::DarkLeaf),
            ([2.6, 1.2], 0.55, 1.0, Mat::DarkLeaf),
            ([6.6, -0.8], 0.5, 0.9, Mat::DarkLeaf),
            ([10.6, -0.8], 0.5, 0.9, Mat::DarkLeaf),
            ([12.8, 1.2], 0.55, 0.9, Mat::DarkLeaf),
            ([14.4, 1.2], 0.55, 0.9, Mat::DarkLeaf),
        ],
        coolers: &[[13.7, 21.9]],
        lot: &[
            [-1422.3, 1536.1],
            [-1440.1, 1536.2],
            [-1439.7, 1571.4],
            [-1422.0, 1571.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
