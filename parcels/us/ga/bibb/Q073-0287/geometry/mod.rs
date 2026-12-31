//! 1314 Hardeman Ave: a flat-roofed shop building of 1974 with a raised part at its door, car parks on three sides and a row of round shrubs along its wall.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0287"],
    address: "1314 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark mahogany-brown brick walls, concrete plinth, pale parapet coping, wide horizontal multi-pane steel windows and vent pipes",
            known: Known::Seen,
            from: "Ground-level walk photos of December 2026",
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

crate::home_detail!(Vec2::new(-1092.2, 549.8));

pub static HOME: Home = Home {
    at: [-1087.86, 535.80, 164.2],
    floor: 28.81,
    coat: Coat {
        wall: C(0x4b2420),
        boards: None,
        base: C(0x8e8c87),
        trim: C(0xdcdad2),
        shutter: C(0x2a302e),
        roof: C(0xd6d3ca),
        door: C(0x2b2c2e),
    },
    parts: &[
        Part::new([0.0, 1.5, 16.6, 24.2], 3.1, 0.12, Crown::Flat(0.28)),
        Part::new([3.8, 0.8, 12.6, 12.0], 4.6, 0.12, Crown::Flat(0.28)),
    ],
    lumps: &[
        // White vertical roof vent and drain downspouts along the brick side wall (IMG_6797).
        ([-0.14, 5.1, 0.0, 5.24], -0.4, 3.35, C(0xe2e2de)),
        ([-0.14, 15.8, 0.0, 15.94], -0.4, 3.35, C(0xe2e2de)),
        ([16.6, 5.1, 16.74, 5.24], -0.4, 3.35, C(0xe2e2de)),
    ],
    walls: &[
        (
            On::Front(1.5),
            &[hole(Kind::Fixed([3, 2]), &[1.8, 14.6], 1.05, [1.05, 2.35])],
        ),
        (
            On::Back(24.2),
            &[
                hole(Kind::Glazed, &[8.3], 0.45, [0.0, 2.1]),
                hole(Kind::Fixed([3, 2]), &[2.2, 5.4, 11.2, 14.4], 1.05, [1.05, 2.35]),
            ],
        ),
        (
            On::Left(0.0),
            &[hole(
                Kind::Fixed([3, 2]),
                &[3.3, 6.8, 10.1, 13.4, 16.7, 20.1],
                1.18,
                [1.05, 2.35],
            )],
        ),
        (
            On::Right(16.6),
            &[hole(
                Kind::Fixed([3, 2]),
                &[3.3, 6.8, 10.1, 13.4, 16.7, 20.1],
                1.18,
                [1.05, 2.35],
            )],
        ),
        (
            On::Front(0.8),
            &[
                hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15]),
                hole(Kind::Fixed([3, 2]), &[5.5, 10.9], 1.05, [1.05, 2.45]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [7.4, -0.3, 9.0, 0.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.2, -0.3], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.5, 24.2, 9.1, 25.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.3, 25.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[[-1.5, -14.0], [17.5, -14.0], [17.5, -0.8], [-1.5, -0.8]],
        )],
        paths: &[
            (Mat::WhitePaint, &[[1.0, -9.0], [2.4, -13.6]], 0.1),
            (Mat::WhitePaint, &[[4.1, -9.0], [5.5, -13.6]], 0.1),
            (Mat::WhitePaint, &[[7.2, -9.0], [8.6, -13.6]], 0.1),
            (Mat::WhitePaint, &[[10.3, -9.0], [11.7, -13.6]], 0.1),
            (Mat::WhitePaint, &[[13.4, -9.0], [14.8, -13.6]], 0.1),
            (Mat::WhitePaint, &[[16.5, -9.0], [17.9, -13.6]], 0.1),
        ],
        shrubs: &[
            ([-1.0, 2.5], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 4.6], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 6.7], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 8.8], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 10.9], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 13.0], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 15.1], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 17.2], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 19.3], 0.5, 0.9, Mat::DarkLeaf),
            ([-1.0, 21.4], 0.5, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1084.5, 577.5, 1.5, 9.5],
            [-1111.5, 543.5, 4.0, 4.4],
            [-1116.0, 541.5, 3.5, 4.4],
            [-1106.0, 568.0, 2.5, 4.2],
        ],
        lot: &[[-1077.8, 517.4], [-1124.4, 530.5], [-1109.9, 584.3], [-1063.3, 572.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
