//! 1348 Hardeman Ave: a large house of about 1880 in two parts, set in a garden with clipped hedges along the pavement, a brick terrace behind and a porch on white posts.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0290"],
    address: "1348 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Hedges with a gap for the walk, terrace of bricks, back porch with white posts, roofs, sheds",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-1132.7, 554.5));

pub static HOME: Home = Home {
    at: [-1129.90, 538.78, 164.8],
    floor: 27.37,
    coat: Coat {
        wall: C(0xede9de),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f3ed),
        shutter: C(0x2a302e),
        roof: C(0x83868a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 4.3, 12.2, 16.8], 7.4, 0.35, Crown::Hip(10.8)),
        Part::new([0.2, 1.6, 5.6, 4.3], 7.38, 0.35, Crown::Hip(8.8)),
        Part::new([0.2, 16.8, 12.2, 22.3], 4.2, 0.12, Crown::Flat(0.0)),
        Part::new([12.2, 14.2, 16.4, 25.1], 3.0, 0.35, Crown::Shed(On::Left(0.0), 5.2)),
        Part::new([0.69, 39.68, 4.88, 45.48], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([-2.25, 37.91, -0.0, 40.41], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([-4.25, 40.41, -1.5, 41.91], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([11.29, 44.69, 15.53, 47.37], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(4.3),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[10.55], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.8),
            &[sash(&[1.7, 4.7, 7.7, 10.7], 0.46, [4.45, 6.4]).panes([2, 1])],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[5.86, 8.99, 12.11, 15.24], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.86, 8.99, 12.11, 15.24], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.2),
            &[
                sash(&[5.93, 9.2, 12.47], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.93, 9.2, 12.47], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Front(1.6),
            &[
                sash(&[1.55, 4.25], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.55, 4.25], 0.46, [4.44, 6.39]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[2.95], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.95], 0.46, [4.44, 6.39]).panes([2, 1]),
            ],
        ),
        (On::Right(5.6), &[sash(&[2.95], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Back(22.3),
            &[sash(&[1.7, 4.7, 7.7, 10.7], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Left(0.2),
            &[sash(&[18.18, 20.93], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Front(14.2), &[sash(&[14.3], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Back(25.1), &[hole(Kind::Glazed, &[14.3], 0.45, [0.0, 2.1])]),
        (On::Left(12.2), &[sash(&[23.65], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Right(16.4),
            &[sash(&[15.56, 18.29, 21.01, 23.74], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (On::Front(39.68), &[hole(Kind::Garage, &[2.78], 1.25, [-1.34, 0.81])]),
        (On::Front(37.91), &[hole(Kind::Door, &[-1.12], 0.42, [-1.34, 0.61])]),
        (On::Front(40.41), &[hole(Kind::Garage, &[-2.88], 1.125, [-1.34, 0.81])]),
        (On::Front(44.69), &[hole(Kind::Garage, &[13.41], 1.25, [-1.34, 0.81])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, 1.6, 12.2, 4.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[5.9, 1.9], [6.95, 1.9], [9.05, 1.9], [11.9, 1.9], [11.9, 4.2]],
            rails: &[
                &[[6.1, 1.9], [6.75, 1.9]],
                &[[9.25, 1.9], [11.7, 1.9]],
                &[[11.9, 2.1], [11.9, 4.0]],
            ],
            steps: &[([8.0, 1.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.5, 25.1, 15.1, 26.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.3, 26.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[1.0, 24.0], [11.0, 24.0], [11.0, 33.0], [1.0, 33.0]])],
        paths: &[(Mat::Concrete, &[[8.0, 0.1], [8.0, -6.3]], 1.4)],
        shrubs: &[
            ([15.4, 0.0], 0.5, 1.26, Mat::DarkLeaf),
            ([15.4, 2.2], 0.5, 1.31, Mat::DarkLeaf),
        ],
        fences: &[(&[[-6.2, 25.5], [-6.4, 42.4]], 1.6, Fence::Boards)],
        coolers: &[[-0.9, 9.2]],
        trees: &[
            [-1122.0, 544.0, 3.5, 7.5],
            [-1126.5, 580.5, 3.0, 5.1],
            [-1133.5, 583.5, 3.0, 2.8],
        ],
        lot: &[[-1124.4, 530.5], [-1146.8, 536.9], [-1132.3, 590.3], [-1109.9, 584.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
