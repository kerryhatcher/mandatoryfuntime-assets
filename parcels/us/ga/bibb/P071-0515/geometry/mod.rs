//! 221 Cleveland Avenue: a yellow house of 1900 with white trim, steep grey-brown gables and a full porch on white columns with turned balusters.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0515"],
    address: "221 Cleveland Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, porch with its cornice, columns on pedestals, turned balusters, wide pale steps with side blocks and urns, walk, dogwood, clipped shrubs, bed with grass-like plants",
            known: Known::Seen,
            from: "Street picture of June 2023 and a photo of a prize given in 2018, looked at only",
        },
        Evidence {
            what: "Grey-brown roof with hips and gables, drive, shed",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-2908.4, 1206.8));

pub static HOME: Home = Home {
    at: [-2896.97, 1205.60, -129.7],
    floor: 47.13,
    coat: Coat {
        wall: C(0xe4c878),
        boards: Some(0.14),
        base: C(0xcfd0c8),
        trim: C(0xf6f4ec),
        shutter: C(0x2a302e),
        roof: C(0x6f675e),
        door: C(0x8fa3ae),
    },
    parts: &[
        Part::new([0.5, 3.6, 12.6, 19.0], 3.7, 0.35, Crown::Hip(7.8)),
        Part::new([10.74, 33.73, 16.26, 37.92], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([1.2, 3.0, 6.8, 9.0], 4.0, 0.4, Crown::Deep(7.2)).on(3.7),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.0),
            &[
                hole(Kind::Glazed, &[8.06], 0.45, [0.0, 2.1]),
                sash(&[2.01, 5.04, 11.09], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.5),
            &[sash(&[5.14, 8.22, 11.3, 14.38, 17.46], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.6),
            &[sash(&[5.14, 8.22, 11.3, 14.38, 17.46], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(33.73), &[hole(Kind::Garage, &[13.5], 1.25, [-0.65, 1.5])]),
        (On::Front(3.6), &[sash(&[3.0, 5.0, 10.6], 0.48, [0.4, 2.6])]),
        (On::Front(3.0), &[sash(&[4.0], 0.4, [4.9, 6.0])]),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.6, 12.6, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Raised(0.14, 0.8),
            posts: &[
                [0.8, 0.9],
                [3.68, 0.9],
                [6.55, 0.9],
                [9.42, 0.9],
                [12.3, 0.9],
                [0.8, 3.5],
                [12.3, 3.5],
            ],
            rails: &[
                &[[1.0, 0.9], [3.47, 0.9]],
                &[[3.88, 0.9], [6.35, 0.9]],
                &[[9.62, 0.9], [12.1, 0.9]],
                &[[0.8, 1.1], [0.8, 3.3]],
                &[[12.3, 1.1], [12.3, 3.3]],
            ],
            steps: &[([7.6, 0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.26, 19.0, 8.86, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.06, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.0, 9.0],
        half: [0.5, 0.4],
        top: 8.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.6, -0.9], [7.6, -2.3]], 1.8)],
        shrubs: &[
            ([1.0, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([2.4, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([3.8, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([5.2, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([10.0, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([11.4, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([12.8, -0.6], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-2930.0, 1226.5, 5.5, 13.3],
            [-2931.5, 1222.5, 4.2, 13.1],
            [-2895.5, 1204.5, 5.5, 8.3],
            [-2915.0, 1220.5, 2.5, 3.4],
            [-2921.5, 1210.0, 2.5, 3.0],
        ],
        lot: &[
            [-2895.1, 1205.0],
            [-2904.8, 1193.3],
            [-2939.5, 1219.2],
            [-2929.2, 1231.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
