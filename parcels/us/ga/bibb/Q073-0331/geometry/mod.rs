//! 607 College Street: the North-Tinsley House of 1855: a wide white house in the Greek style with a deep porch on square posts round three sides, long windows with black shutters, a lace of iron for a rail, and a white picket fence that dips between posts with balls on top.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0331"],
    address: "607 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls, square posts, iron lattice rail, long windows with shutters, door between lights, stone steps with two boulders, brick walk; brick carriage house with round windows, awning and glass doors behind the pool",
            known: Known::Seen,
            from: "Photo of the county assessor of 2011",
        },
        Evidence {
            what: "Picket fence that dips, its gate with fretwork, magnolia and cedar",
            known: Known::Seen,
            from: "Photos of 2011 on the site Flickr, looked at only",
        },
        Evidence {
            what: "Frame on a stone foundation, square Doric posts, Italian brackets, brick stair to the garden",
            known: Known::Seen,
            from: "Owens collection, Digital Library of Georgia",
        },
        Evidence {
            what: "Metal roofs, round basin with its garden, pool",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Middle of 48 feet, porch 8 feet deep",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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
    also: &[Vec2::new(-960.4, 642.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-902.4, 636.4));

pub static HOME: Home = Home {
    at: [-890.32, 643.48, -105.3],
    floor: 38.11,
    coat: Coat {
        wall: C(0xf2f1ed),
        boards: Some(0.14),
        base: C(0x9a9489),
        trim: C(0xf7f6f2),
        shutter: C(0x1e2223),
        roof: C(0x7f878d),
        door: C(0xf2f0ea),
    },
    parts: &[
        Part::new([4.1, 2.5, 16.4, 14.4], 5.6, 0.02, Crown::Bare),
        Part::new([1.7, 14.4, 19.6, 20.6], 5.7, 0.12, Crown::Flat(0.0)),
        // The alley lies 3.8 m below the main floor (data/ground/1m).
        // Carriage house eaves and ridge are 6.5 and 9.7 m above that grade.
        Part::new([15.9, 62.74, 26.35, 73.79], 2.7, 0.35, Crown::Hip(5.9)).ink(C(0x9a5542)),
        Part::new([1.4, 2.5, 19.1, 14.4], 8.5, 0.3, Crown::Wide(10.4)).on(5.6),
    ],
    walls: &[
        (On::Front(2.5), &[hole(Kind::Glazed, &[10.3], 0.48, [0.0, 2.15])]),
        (
            On::Left(4.1),
            &[sash(&[3.99, 6.96, 9.94, 12.91], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Right(16.4),
            &[sash(&[3.99, 6.96, 9.94, 12.91], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Front(14.4),
            &[sash(&[2.8, 17.95], 0.46, [0.65, 2.75]).panes([2, 4]).shutters()],
        ),
        (
            On::Back(20.6),
            &[sash(&[3.19, 6.18, 9.16, 12.14, 15.13, 18.11], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Left(1.7),
            &[sash(&[15.95, 19.05], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Right(19.6),
            &[sash(&[15.95, 19.05], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Front(62.74),
            &[
                sash(&[17.64, 21.12, 24.61], 0.46, [-2.65, -0.55]).panes([2, 4]),
                sash(&[17.64, 21.12, 24.61], 0.46, [0.45, 2.25])
                    .panes([2, 4])
                    .shutters(),
            ],
        ),
        (
            On::Back(73.79),
            &[
                hole(Kind::Glazed, &[21.12], 0.45, [-3.3, -1.2]),
                sash(&[17.64, 24.61], 0.46, [-2.65, -0.55]).panes([2, 4]),
                sash(&[17.64, 24.61], 0.46, [0.45, 2.25]).panes([2, 4]),
            ],
        ),
        (
            On::Left(15.9),
            &[
                sash(&[64.12, 66.88, 69.65, 72.41], 0.46, [-2.65, -0.55]).panes([2, 4]),
                sash(&[64.12, 66.88, 69.65, 72.41], 0.46, [0.45, 2.25]).panes([2, 4]),
            ],
        ),
        (
            On::Right(26.35),
            &[
                sash(&[64.12, 66.88, 69.65, 72.41], 0.46, [-2.65, -0.55]).panes([2, 4]),
                sash(&[64.12, 66.88, 69.65, 72.41], 0.46, [0.45, 2.25]).panes([2, 4]),
            ],
        ),
        (
            On::Front(2.5),
            &[sash(&[5.6, 7.9, 12.7, 15.0], 0.55, [0.05, 3.4])
                .panes([2, 4])
                .shutters()],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.4, 0.1, 19.1, 2.5],
            y: [-0.06, 5.25],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 6.4),
            post: Post::Square(0.17),
            posts: &[
                [1.7, 0.4],
                [4.55, 0.4],
                [7.4, 0.4],
                [9.25, 0.4],
                [11.35, 0.4],
                [13.1, 0.4],
                [15.95, 0.4],
                [18.8, 0.4],
                [1.7, 2.4],
                [18.8, 2.4],
            ],
            rails: &[
                &[[1.9, 0.4], [4.35, 0.4]],
                &[[4.75, 0.4], [7.2, 0.4]],
                &[[7.6, 0.4], [9.05, 0.4]],
                &[[11.55, 0.4], [12.9, 0.4]],
                &[[13.3, 0.4], [15.75, 0.4]],
                &[[16.15, 0.4], [18.6, 0.4]],
                &[[1.7, 0.6], [1.7, 2.2]],
                &[[18.8, 0.6], [18.8, 2.2]],
            ],
            steps: &[([10.3, 0.1], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.4, 2.5, 4.1, 14.4],
            y: [-0.06, 5.25],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.17),
            posts: &[[1.7, 2.8], [1.7, 5.68], [1.7, 8.55], [1.7, 11.42], [1.7, 14.3]],
            rails: &[
                &[[1.7, 3.0], [1.7, 5.48]],
                &[[1.7, 5.88], [1.7, 8.35]],
                &[[1.7, 8.75], [1.7, 11.23]],
                &[[1.7, 11.62], [1.7, 14.1]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [16.4, 2.5, 19.1, 14.4],
            y: [-0.06, 5.25],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.17),
            posts: &[[18.8, 2.8], [18.8, 5.68], [18.8, 8.55], [18.8, 11.42], [18.8, 14.3]],
            rails: &[
                &[[18.8, 3.0], [18.8, 5.48]],
                &[[18.8, 5.88], [18.8, 8.35]],
                &[[18.8, 8.75], [18.8, 11.23]],
                &[[18.8, 11.62], [18.8, 14.1]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.4, 20.6, 18.6, 22.6],
            y: [-0.06, 3.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.17),
            posts: &[
                [2.7, 20.9],
                [2.7, 22.5],
                [18.3, 20.9],
                [18.3, 22.5],
                [5.3, 22.3],
                [7.9, 22.3],
                [10.5, 22.3],
                [13.1, 22.3],
                [15.7, 22.3],
            ],
            rails: &[
                &[[2.7, 21.1], [2.7, 22.3]],
                &[[18.3, 21.1], [18.3, 22.3]],
                &[[2.9, 22.3], [5.1, 22.3]],
                &[[5.5, 22.3], [7.7, 22.3]],
                &[[8.1, 22.3], [10.3, 22.3]],
                &[[10.7, 22.3], [12.9, 22.3]],
                &[[13.3, 22.3], [15.5, 22.3]],
                &[[15.9, 22.3], [18.1, 22.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [20.32, 73.79, 21.93, 74.89],
            y: [-3.36, -0.96],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([21.12, 74.89], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.0, 5.6],
            half: [0.5, 0.4],
            top: 11.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.2, 11.2],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.6, 8.8],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[10.3, -1.4], [10.3, -19.51]], 1.9)],
        shrubs: &[
            ([2.4, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([3.8, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([5.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([6.6, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([14.0, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([15.4, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([16.8, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([18.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-944.0, 658.5, 7.0, 21.6],
            [-879.0, 628.0, 7.0, 21.4],
            [-887.0, 637.0, 7.0, 21.0],
            [-876.0, 623.0, 5.0, 20.6],
            [-885.0, 644.0, 7.0, 19.6],
            [-915.5, 655.5, 4.5, 18.7],
            [-892.0, 647.5, 5.0, 17.6],
            [-886.5, 616.0, 7.0, 15.5],
            [-931.5, 631.5, 4.5, 14.8],
            [-932.0, 647.0, 6.0, 12.1],
            [-907.5, 622.0, 3.0, 12.1],
            [-913.0, 622.5, 3.5, 12.4],
            [-905.5, 653.0, 3.0, 10.1],
            [-951.0, 646.5, 3.0, 8.5],
            [-900.0, 646.5, 2.0, 7.8],
            [-941.0, 631.5, 4.0, 5.8],
        ],
        lot: &[
            [-878.2, 613.4],
            [-965.3, 636.0],
            [-960.5, 651.2],
            [-955.8, 668.5],
            [-869.8, 646.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
