//! 1605 Rembert Avenue: a house of 1890 with two storeys in pale aqua boards, a gabled wing at its left, a small balcony and a porch with turned posts.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0412"],
    address: "1605 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Aqua boards, white trim, pointed vent in the gable, brackets, windows, balcony with its rail, porch with four turned posts and fan brackets, brick steps with iron rails, white screen door, concrete walk, lawn and shrubs, picket fence",
            known: Known::Seen,
            from: "Photos of 2025 in a packet of the design review",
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

crate::home_detail!(Vec2::new(-1380.0, 1301.7));

pub static HOME: Home = Home {
    at: [-1387.08, 1310.80, -1.3],
    floor: 31.30,
    coat: Coat {
        wall: C(0x93d3d2),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf5f5f0),
        shutter: C(0x2a302e),
        roof: C(0x54463e),
        door: C(0xf0efe8),
    },
    parts: &[
        Part::new([1.13, 0.4, 5.6, 15.0], 7.0, 0.35, Crown::Deep(10.4)).brackets(),
        Part::new([5.6, 3.0, 13.5, 15.0], 7.0, 0.35, Crown::Hip(10.6)).brackets(),
        Part::new([1.13, 15.0, 11.8, 16.5], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([2.3, 16.5, 7.3, 21.3], 3.4, 0.35, Crown::Deep(5.6)),
    ],
    // The balcony between the upper windows.
    lumps: &[
        ([8.6, 2.45, 10.9, 3.02], 4.1, 4.22, C(0xf5f5f0)),
        ([8.6, 2.45, 10.9, 2.52], 4.22, 5.1, C(0xf5f5f0)),
    ],
    walls: &[
        (
            On::Front(0.4),
            &[
                sash(&[3.36], 0.46, [0.65, 2.75]),
                sash(&[3.36], 0.46, [4.25, 6.2]),
                sash(&[3.36], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Back(15.0),
            &[sash(&[3.36], 0.46, [4.25, 6.2]), sash(&[3.36], 0.36, [7.35, 8.45])],
        ),
        (
            On::Left(1.13),
            &[
                sash(&[1.86, 4.78, 7.7, 10.62, 13.54], 0.46, [0.65, 2.75]),
                sash(&[1.86, 4.78, 7.7, 10.62, 13.54], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Right(5.6), &[sash(&[1.6], 0.46, [0.65, 2.75])]),
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15]),
                sash(&[9.55, 12.18], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[12.65], 0.46, [0.65, 2.75]),
                sash(&[6.92, 9.55, 12.18], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(13.5),
            &[
                sash(&[4.5, 7.5, 10.5, 13.5], 0.46, [0.65, 2.75]),
                sash(&[4.5, 7.5, 10.5, 13.5], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Back(16.5), &[sash(&[9.57], 0.46, [0.65, 2.75])]),
        (On::Left(1.13), &[sash(&[15.75], 0.46, [0.65, 2.75])]),
        (On::Right(11.8), &[sash(&[15.75], 0.46, [0.65, 2.75])]),
        (On::Front(16.5), &[sash(&[4.8], 0.36, [3.75, 4.61])]),
        (
            On::Back(21.3),
            &[
                hole(Kind::Glazed, &[6.05], 0.45, [0.0, 2.1]),
                sash(&[3.55], 0.46, [0.65, 2.75]),
                sash(&[4.8], 0.36, [3.75, 4.61]),
            ],
        ),
        (On::Left(2.3), &[sash(&[17.7, 20.1], 0.46, [0.65, 2.75])]),
        (On::Right(7.3), &[sash(&[17.7, 20.1], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, 0.4, 13.5, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.2),
            post: Post::Turned(0.09),
            posts: &[[5.9, 0.7], [8.33, 0.7], [10.77, 0.7], [13.2, 0.7], [13.2, 2.9]],
            rails: &[
                &[[8.53, 0.7], [10.57, 0.7]],
                &[[10.97, 0.7], [13.0, 0.7]],
                &[[13.2, 0.9], [13.2, 2.7]],
            ],
            steps: &[([6.9, 0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.25, 21.3, 6.85, 22.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.05, 22.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.4, 8.2],
        half: [0.5, 0.4],
        top: 12.0,
        ink: C(0x9a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[8.6, 19.4], [15.8, 19.4], [15.8, 25.6], [8.6, 25.6]])],
        paths: &[(Mat::RedPaver, &[[6.9, -1.1], [6.9, -6.75]], 1.4)],
        shrubs: &[
            ([1.8, -0.6], 0.7, 1.2, Mat::DarkLeaf),
            ([3.4, -0.6], 0.7, 1.1, Mat::DarkLeaf),
            ([5.0, -0.6], 0.5, 0.9, Mat::DarkLeaf),
            ([9.4, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([11.4, -0.6], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1395.5, 1301.0, 7.0, 20.8],
            [-1391.0, 1296.5, 6.0, 20.3],
            [-1384.0, 1278.0, 7.0, 19.8],
        ],
        lot: &[
            [-1373.6, 1272.9],
            [-1395.8, 1273.0],
            [-1395.4, 1314.3],
            [-1372.2, 1314.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
