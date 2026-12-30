//! 1360 Forsyth St: a tan clapboard house with red porch posts and two orange brick chimneys.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0387"],
    address: "1360 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark red posts and rail, pale brick base, tan siding and dense shrubs",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Front gable and two chimneys",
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

crate::home_detail!(Vec2::new(-1094.3, 860.6));

pub static HOME: Home = Home {
    at: [-1089.98, 846.42, 168.7],
    floor: 25.83,
    coat: Coat {
        wall: C(0xd8bf83),
        boards: Some(0.14),
        base: C(0xd5cdbd),
        trim: C(0x762f32),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.42, 3.0, 15.0, 24.0], 4.4, 0.35, Crown::Hip(7.55)),
        Part::new([9.9, 0.25, 15.0, 7.9], 4.4, 0.3, Crown::Deep(6.9)).on(4.1),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[5.5], 0.48, [0.0, 2.15]),
                sash(&[1.88, 7.71, 10.63, 13.54], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[7.71], 0.45, [0.0, 2.1]),
                sash(&[1.88, 4.79, 10.63, 13.54], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.42),
            &[sash(&[4.5, 7.5, 10.5, 13.5, 16.5, 19.5, 22.5], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(15.0),
            &[sash(&[4.5, 7.5, 10.5, 13.5, 16.5, 19.5, 22.5], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.42, 0.0, 10.0, 3.0],
            y: [-0.06, 2.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.72, 0.3],
                [3.71, 0.3],
                [6.71, 0.3],
                [9.7, 0.3],
                [0.72, 2.9],
                [9.7, 2.9],
            ],
            rails: &[
                &[[0.92, 0.3], [3.51, 0.3]],
                &[[6.91, 0.3], [9.5, 0.3]],
                &[[0.72, 0.5], [0.72, 2.7]],
                &[[9.7, 0.5], [9.7, 2.7]],
            ],
            steps: &[([5.5, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.91, 24.0, 8.51, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.71, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [10.2, 9.3],
            half: [0.5, 0.4],
            top: 8.25,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.6, 11.2],
            half: [0.5, 0.4],
            top: 8.15,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.5, -1.5], [5.5, -3.9]], 1.4)],
        shrubs: &[
            ([1.0, -1.0], 0.86, 1.75, Mat::DarkLeaf),
            ([3.0, -1.0], 0.86, 1.75, Mat::DarkLeaf),
            ([8.0, -1.0], 0.86, 1.75, Mat::DarkLeaf),
            ([10.0, -1.0], 0.86, 1.75, Mat::DarkLeaf),
            ([12.0, -1.0], 0.86, 1.75, Mat::DarkLeaf),
        ],
        trees: &[
            [-1097.0, 874.0, 3.0, 21.5],
            [-1088.5, 877.5, 2.5, 18.7],
            [-1083.5, 880.0, 6.5, 17.5],
        ],
        lot: &[[-1087.0, 849.5], [-1104.5, 850.2], [-1095.4, 884.7], [-1078.7, 881.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
