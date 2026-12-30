//! 868 Cherry St: three narrow houses alike under long gabled roofs, on a bank above the street with a low brick wall and stairs up to their walks.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0336"],
    address: "868 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream and tan boards, porches on brick piers and on white posts, white rails, stairs with iron rails, low brick wall, clipped shrubs, cedar",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Three roofs, walks, car park behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "How far the two lower houses stand under the first, from the ground before them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The sides and the back",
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
    also: &[Vec2::new(-434.2, 177.3), Vec2::new(-422.5, 177.8)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-443.9, 175.2));

pub static HOME: Home = Home {
    at: [-439.63, 165.12, -179.9],
    floor: 11.92,
    coat: Coat {
        wall: C(0xe9e0c8),
        boards: Some(0.14),
        base: C(0x874a3a),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0x4f5357),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.44, 4.2, 8.6, 19.85], 7.4, 0.35, Crown::Deep(11.6)),
        Part::new([-8.55, 4.1, -0.3, 20.75], 5.9, 0.4, Crown::Hip(9.1)).ink(C(0xd3c2a0)),
        Part::new([-20.24, 4.65, -11.9, 20.7], 7.0, 0.4, Crown::Hip(9.8)).ink(C(0xe4dccb)),
    ],
    walls: &[
        (
            On::Front(4.2),
            &[
                hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15]),
                sash(&[4.52, 7.24], 0.46, [0.65, 2.75]),
                sash(&[4.52], 0.36, [7.75, 8.85]),
            ],
        ),
        (
            On::Back(19.85),
            &[
                hole(Kind::Glazed, &[4.52], 0.45, [0.0, 2.1]),
                sash(&[1.8, 7.24], 0.46, [0.65, 2.75]),
                sash(&[1.8, 4.52, 7.24], 0.46, [4.45, 6.4]),
                sash(&[4.52], 0.36, [7.75, 8.85]),
            ],
        ),
        (
            On::Left(0.44),
            &[
                sash(&[5.77, 8.89, 12.03, 15.16, 18.29], 0.46, [0.65, 2.75]),
                sash(&[5.77, 8.89, 12.03, 15.16, 18.29], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Right(8.6),
            &[
                sash(&[5.77, 8.89, 12.03, 15.16, 18.29], 0.46, [0.65, 2.75]),
                sash(&[5.77, 8.89, 12.03, 15.16, 18.29], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Front(4.1),
            &[
                hole(Kind::Glazed, &[-2.4], 0.46, [-0.67, 1.48]),
                sash(&[-6.49], 0.46, [-0.07, 1.83]),
                sash(&[-6.49, -2.36], 0.46, [3.43, 5.13]),
            ],
        ),
        (
            On::Left(-8.55),
            &[
                sash(&[6.18, 10.34, 14.51, 18.67], 0.45, [-0.07, 1.83]),
                sash(&[6.18, 10.34, 14.51, 18.67], 0.45, [3.43, 5.13]),
            ],
        ),
        (
            On::Right(-0.3),
            &[
                sash(&[6.18, 10.34, 14.51, 18.67], 0.45, [-0.07, 1.83]),
                sash(&[6.18, 10.34, 14.51, 18.67], 0.45, [3.43, 5.13]),
            ],
        ),
        (
            On::Back(20.75),
            &[
                sash(&[-6.49, -2.36], 0.45, [-0.07, 1.83]),
                sash(&[-6.49, -2.36], 0.45, [3.43, 5.13]),
            ],
        ),
        (
            On::Front(4.65),
            &[
                hole(Kind::Glazed, &[-14.0], 0.46, [-1.01, 1.14]),
                sash(&[-18.15], 0.46, [-0.41, 1.49]),
                sash(&[-18.15, -13.98], 0.46, [3.09, 4.79]),
            ],
        ),
        (
            On::Left(-20.24),
            &[
                sash(&[6.66, 10.67, 14.68, 18.69], 0.45, [-0.41, 1.49]),
                sash(&[6.66, 10.67, 14.68, 18.69], 0.45, [3.09, 4.79]),
            ],
        ),
        (
            On::Right(-11.9),
            &[
                sash(&[6.66, 10.67, 14.68, 18.69], 0.45, [-0.41, 1.49]),
                sash(&[6.66, 10.67, 14.68, 18.69], 0.45, [3.09, 4.79]),
            ],
        ),
        (
            On::Back(20.7),
            &[
                sash(&[-18.15, -13.98], 0.45, [-0.41, 1.49]),
                sash(&[-18.15, -13.98], 0.45, [3.09, 4.79]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.44, 0.0, 8.6, 4.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Brick(0.24),
            posts: &[
                [0.74, 0.3],
                [1.35, 0.3],
                [3.45, 0.3],
                [5.78, 0.3],
                [8.3, 0.3],
                [0.74, 4.1],
                [8.3, 4.1],
            ],
            rails: &[
                &[[3.65, 0.3], [5.58, 0.3]],
                &[[5.98, 0.3], [8.1, 0.3]],
                &[[0.74, 0.5], [0.74, 3.9]],
                &[[8.3, 0.5], [8.3, 3.9]],
            ],
            steps: &[([2.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.72, 19.85, 5.32, 20.95],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.52, 20.95], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-8.55, 1.3, -0.3, 4.1],
            y: [-0.73, 1.98],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[-8.25, 1.6], [-5.7, 1.6], [-3.15, 1.6], [-0.6, 1.6]],
            rails: &[
                &[[-8.05, 1.6], [-5.9, 1.6]],
                &[[-5.5, 1.6], [-3.35, 1.6]],
                &[[-8.25, 1.8], [-8.25, 4.0]],
                &[[-0.6, 1.8], [-0.6, 4.0]],
            ],
            steps: &[([-1.87, 1.3], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-20.24, 1.6, -11.9, 4.65],
            y: [-1.07, 1.64],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[-19.94, 1.9], [-17.36, 1.9], [-14.78, 1.9], [-12.2, 1.9]],
            rails: &[
                &[[-19.74, 1.9], [-17.56, 1.9]],
                &[[-17.16, 1.9], [-14.98, 1.9]],
                &[[-19.94, 2.1], [-19.94, 4.55]],
                &[[-12.2, 2.1], [-12.2, 4.55]],
            ],
            steps: &[([-13.49, 1.6], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.4, 12.0],
        half: [0.5, 0.4],
        top: 12.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.4, -1.5], [2.4, -5.23]], 1.4)],
        shrubs: &[
            ([6.4, -1.0], 0.6, 0.9, Mat::DarkLeaf),
            ([7.6, -1.0], 0.6, 0.9, Mat::DarkLeaf),
            ([-6.6, -0.2], 0.6, 0.9, Mat::DarkLeaf),
            ([-18.6, 0.2], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-420.5, 164.0, 4.5, 9.9],
            [-448.5, 193.0, 3.5, 9.8],
            [-448.5, 188.0, 3.5, 9.0],
            [-448.5, 201.0, 3.0, 8.1],
            [-429.5, 180.0, 1.5, 8.5],
            [-441.5, 186.0, 1.5, 8.3],
            [-437.0, 187.0, 1.5, 7.0],
            [-426.0, 189.0, 2.0, 2.7],
        ],
        lot: &[[-416.1, 204.6], [-415.7, 159.8], [-451.0, 160.3], [-450.9, 204.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
