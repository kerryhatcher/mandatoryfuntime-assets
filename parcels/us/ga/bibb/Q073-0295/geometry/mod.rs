//! 626 College Street: a large cream house of 1850 under a pale metal roof with a flat middle, with a deep porch on square white columns along its front and its north side, a gable at the right, and a long pool behind it.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0295"],
    address: "626 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, square columns, brick bases, door between lights, door over the porch, gable with its window, brackets, stone walk",
            known: Known::Seen,
            from: "Photo of the county assessor of 2017",
        },
        Evidence {
            what: "Two-floor brick garage with its balcony, pool, pierced brick wall",
            known: Known::Seen,
            from: "Photos of the county assessor of 2018",
        },
        Evidence {
            what: "Brick wall at the sidewalk, steps, magnolia",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Flat middle of the roof with its vents, chimneys, pool",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Main part, wrapped porch",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-819.3, 654.9));

pub static HOME: Home = Home {
    at: [-835.66, 647.93, 75.1],
    floor: 39.02,
    coat: Coat {
        wall: C(0xe8dcbd),
        boards: Some(0.14),
        base: C(0x8a4638),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0xc6cacc),
        door: C(0x5a3a28),
    },
    parts: &[
        Part::new(
            [3.6, 6.0, 19.0, 20.2],
            9.2,
            0.35,
            Crown::Deck([7.2, 9.6, 16.6, 16.6], 11.4),
        ),
        Part::new([7.4, 20.2, 18.4, 23.6], 7.6, 0.35, Crown::Hip(8.4)).brackets(),
        Part::new([4.0, 20.2, 7.4, 26.8], 4.7, 0.12, Crown::Flat(0.0)),
        Part::new([7.4, 23.6, 9.8, 26.8], 4.7, 0.12, Crown::Flat(0.0)),
        Part::new([-3.18, 40.3, 1.41, 48.15], 3.9, 0.12, Crown::Flat(0.0)).ink(C(0x8a4034)),
        Part::new([13.8, 5.6, 18.9, 12.0], 9.2, 0.6, Crown::Deep(11.0)).on(4.6),
        Part::new([1.37, 42.0, 3.0, 46.4], 0.85, 0.04, Crown::Flat(0.0))
            .on(0.65)
            .ink(C(0xf0efe8)),
    ],
    walls: &[
        (On::Front(6.0), &[hole(Kind::Glazed, &[8.8], 0.48, [0.0, 2.15])]),
        (
            On::Left(3.6),
            &[
                sash(&[7.42, 10.26, 13.1, 15.94, 18.78], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[19.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(19.0),
            &[
                sash(&[7.42, 10.26, 13.1, 15.94, 18.78], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[7.42, 10.26, 13.1, 15.94, 18.78], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.6),
            &[
                sash(&[11.23, 14.1, 16.97], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[11.23, 14.1, 16.97], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(18.4),
            &[
                sash(&[21.9], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.9], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(26.8),
            &[
                hole(Kind::Glazed, &[5.7], 0.45, [0.0, 2.1]),
                sash(&[5.7], 0.42, [3.1, 4.25]).panes([1, 1]),
            ],
        ),
        (
            On::Left(4.0),
            &[
                sash(&[21.85, 25.15], 0.42, [0.65, 1.95]).panes([1, 1]),
                sash(&[21.85, 25.15], 0.42, [3.1, 4.25]).panes([1, 1]),
            ],
        ),
        (
            On::Back(26.8),
            &[
                sash(&[8.6], 0.42, [0.65, 1.95]).panes([1, 1]),
                sash(&[8.6], 0.42, [3.1, 4.25]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.8),
            &[
                sash(&[25.2], 0.42, [0.65, 1.95]).panes([1, 1]),
                sash(&[25.2], 0.42, [3.1, 4.25]).panes([1, 1]),
            ],
        ),
        (
            On::Front(6.0),
            &[
                sash(&[5.2, 12.4, 14.0, 17.0], 0.5, [0.3, 3.0]).panes([1, 1]),
                hole(Kind::Glazed, &[8.8], 0.5, [4.75, 7.1]),
                sash(&[5.4, 12.0], 0.5, [5.3, 7.5]).panes([1, 1]),
            ],
        ),
        (
            On::Front(5.6),
            &[
                sash(&[15.5, 17.1], 0.55, [5.3, 7.4]).panes([1, 1]),
                sash(&[16.3], 0.32, [9.3, 10.0]).panes([1, 1]),
            ],
        ),
        (
            On::Front(40.3),
            &[
                hole(Kind::Garage, &[-0.9], 1.45, [-1.96, 0.5]),
                sash(&[-0.9], 0.5, [1.6, 3.0]).panes([1, 1]),
            ],
        ),
        (On::Right(1.41), &[hole(Kind::Entrance, &[44.2], 0.8, [0.9, 3.0])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 1.6, 19.0, 6.0],
            y: [-0.06, 4.25],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.22),
            posts: &[
                [0.9, 1.9],
                [4.46, 1.9],
                [7.75, 1.9],
                [9.85, 1.9],
                [11.58, 1.9],
                [15.14, 1.9],
                [18.7, 1.9],
                [0.9, 5.9],
                [18.7, 5.9],
            ],
            rails: &[
                &[[1.1, 1.9], [4.26, 1.9]],
                &[[4.66, 1.9], [7.55, 1.9]],
                &[[10.05, 1.9], [11.38, 1.9]],
                &[[11.78, 1.9], [14.94, 1.9]],
                &[[15.34, 1.9], [18.5, 1.9]],
                &[[0.9, 2.1], [0.9, 5.7]],
                &[[18.7, 2.1], [18.7, 5.7]],
            ],
            steps: &[([8.8, 1.6], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.6, 6.0, 3.6, 18.6],
            y: [-0.06, 4.25],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.22),
            posts: &[[0.9, 6.3], [0.9, 10.37], [0.9, 14.43], [0.9, 18.5], [3.3, 18.3]],
            rails: &[
                &[[0.9, 6.5], [0.9, 10.17]],
                &[[0.9, 10.57], [0.9, 14.23]],
                &[[0.9, 14.63], [0.9, 18.3]],
                &[[1.1, 18.3], [3.1, 18.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.9, 26.8, 6.5, 27.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.7, 27.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.2, 10.4],
            half: [0.5, 0.4],
            top: 13.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [5.2, 16.2],
            half: [0.5, 0.4],
            top: 13.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [17.8, 8.9],
            half: [0.5, 0.4],
            top: 13.7,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [17.8, 16.4],
            half: [0.5, 0.4],
            top: 13.7,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::Concrete, &[[11.6, 30.0], [20.0, 30.0], [20.0, 49.0], [11.6, 49.0]]),
            (Mat::Water, &[[13.7, 31.8], [17.9, 31.8], [17.9, 47.0], [13.7, 47.0]]),
        ],
        paths: &[(Mat::Stone, &[[8.8, 0.1], [8.8, -5.28]], 2.4)],
        shrubs: &[
            ([1.6, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([3.2, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([4.8, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([6.4, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([11.4, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([13.0, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([14.6, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([16.2, 0.7], 0.9, 1.2, Mat::DarkLeaf),
            ([17.8, 0.7], 0.9, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-789.0, 641.0, 7.0, 17.8],
            [-835.5, 659.5, 5.5, 18.2],
            [-835.5, 669.0, 7.0, 17.9],
            [-807.0, 643.5, 4.5, 13.6],
            [-812.0, 642.5, 4.0, 12.8],
            [-838.0, 647.9, 2.0, 11.1],
            [-798.5, 659.5, 2.5, 4.5],
            [-803.0, 655.0, 2.5, 4.9],
        ],
        lot: &[[-788.5, 633.3], [-841.3, 647.7], [-835.3, 669.9], [-782.5, 655.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
