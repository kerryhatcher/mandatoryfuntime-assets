//! 2585 Napier Avenue: the Arthur B. Moore House, a long cream house with one and a half storeys under a red tile roof with cross gables, two white chimneys and a porch on square piers.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O074-0573"],
    address: "2585 Napier Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls, red tiles, front gable with a vent between two small windows, porch with a white blind, second small porch with a door, shed dormer, white chimneys, row of clipped shrubs, tall narrow conifer, red fence",
            known: Known::Seen,
            from: "Street picture of November 2026, looked at only",
        },
        Evidence {
            what: "Red roofs, vents, wall along the street, drive and garage behind",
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
    also: &[Vec2::new(-2505.1, 1941.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2498.9, 1970.0));

pub static HOME: Home = Home {
    at: [-2496.78, 1985.84, -33.3],
    floor: 55.49,
    coat: Coat {
        wall: C(0xf1ede1),
        boards: None,
        base: C(0xcfc8b8),
        trim: C(0xf7f5ee),
        shutter: C(0x2a302e),
        roof: C(0xa8432f),
        door: C(0x6a4a38),
    },
    parts: &[
        Part::new([1.0, 3.6, 12.4, 28.6], 3.7, 0.35, Crown::Deep(8.0)),
        Part::new([12.4, 9.4, 13.9, 15.8], 2.9, 0.35, Crown::Shed(On::Left(0.0), 3.7)),
        Part::new([13.94, 38.92, 21.72, 47.56], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.8, 8.8, 12.6, 13.0], 3.9, 0.35, Crown::Wide(8.2)).on(3.6),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[10.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(28.6),
            &[
                hole(Kind::Glazed, &[8.12], 0.45, [0.0, 2.1]),
                sash(&[2.42, 5.28, 10.97], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.7], 0.36, [4.05, 5.15]).panes([3, 2]),
            ],
        ),
        (
            On::Left(1.0),
            &[sash(
                &[5.16, 8.29, 11.41, 14.54, 17.66, 20.79, 23.91, 27.04],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 2])],
        ),
        (
            On::Right(12.4),
            &[sash(&[5.0, 7.8, 17.4, 20.6, 23.8, 27.0], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (On::Front(9.4), &[sash(&[13.15], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Back(15.8), &[sash(&[13.15], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Right(13.9),
            &[sash(&[11.0, 14.2], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Front(38.92),
            &[
                hole(Kind::Garage, &[15.88], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[19.77], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(3.6),
            &[
                sash(&[3.4, 6.6], 0.6, [0.6, 2.5]).panes([3, 2]),
                hole(Kind::Louvre, &[6.7], 0.35, [5.0, 5.9]),
                sash(&[5.4, 8.0], 0.32, [4.9, 5.7]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.6, 0.2, 8.8, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(6.4),
            post: Post::Square(0.26),
            posts: &[[1.9, 0.5], [5.2, 0.5], [8.5, 0.5], [1.9, 3.5], [8.5, 3.5]],
            rails: &[
                &[[2.1, 0.5], [5.0, 0.5]],
                &[[5.4, 0.5], [8.3, 0.5]],
                &[[1.9, 0.7], [1.9, 3.3]],
                &[[8.5, 0.7], [8.5, 3.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.33, 28.6, 8.93, 29.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.12, 29.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.4, 16.4],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0xf0ede4),
        },
        Stack {
            at: [9.6, 23.4],
            half: [0.5, 0.4],
            top: 9.2,
            ink: C(0xf0ede4),
        },
        Stack {
            at: [1.8, 8.0],
            half: [0.5, 0.4],
            top: 8.6,
            ink: C(0xf0ede4),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[10.6, 2.1], [10.6, -14.8]], 1.2)],
        shrubs: &[
            ([-1.5, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([0.4, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([2.3, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([4.2, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([6.1, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([8.0, -5.4], 0.8, 1.1, Mat::DarkLeaf),
            ([15.4, -3.0], 0.7, 4.6, Mat::DarkLeaf),
        ],
        coolers: &[[15.7, 9.2]],
        trees: &[
            [-2512.0, 1943.5, 5.9, 20.4],
            [-2497.0, 1947.0, 6.0, 19.6],
            [-2487.5, 1962.0, 6.0, 19.4],
            [-2499.0, 1943.5, 4.8, 18.5],
            [-2505.0, 1947.0, 3.0, 17.7],
            [-2490.5, 1956.0, 2.5, 17.0],
            [-2492.0, 1996.0, 2.0, 10.5],
            [-2512.5, 1971.0, 4.5, 6.8],
            [-2472.5, 1979.0, 5.5, 6.3],
            [-2477.0, 1988.0, 2.5, 6.5],
            [-2483.0, 1975.0, 2.5, 4.8],
        ],
        lot: &[
            [-2502.8, 1937.0],
            [-2526.6, 1952.5],
            [-2496.5, 1996.4],
            [-2487.9, 1998.0],
            [-2468.4, 1984.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
