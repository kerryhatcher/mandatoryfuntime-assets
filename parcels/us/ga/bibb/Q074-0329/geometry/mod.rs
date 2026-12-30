//! 459 Spring St: a narrow house with a steep pale roof in front and a low wing behind, a porch with white posts and a walk of bricks beside it. It has had an award of Historic Macon for its care.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0329"],
    address: "459 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-525.6, 248.7));

pub static HOME: Home = Home {
    at: [-518.63, 253.49, -95.7],
    floor: 18.29,
    coat: Coat {
        wall: C(0xece8dc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf6f5f0),
        shutter: C(0x2a302e),
        roof: C(0xb9bab6),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.7, 2.0, 9.5, 12.0], 6.6, 0.35, Crown::Deep(10.2)),
        Part::new([1.7, 12.0, 7.9, 24.6], 2.8, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([0.0, 13.0, 1.7, 20.4], 2.8, 0.35, Crown::Shed(On::Right(0.0), 3.4)),
    ],
    walls: &[
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[3.2], 0.48, [0.0, 2.15]),
                sash(&[5.6, 8.2], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[5.6], 0.36, [6.95, 8.05]).panes([2, 1]),
            ],
        ),
        (
            On::Back(12.0),
            &[
                sash(&[8.7], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[8.7], 0.46, [4.05, 5.8]).panes([2, 1]),
                sash(&[5.6], 0.36, [6.95, 8.05]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.7),
            &[
                sash(&[3.67, 7.0, 10.33], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.67, 7.0, 10.33], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.5),
            &[
                sash(&[3.67, 7.0, 10.33], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.67, 7.0, 10.33], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Back(24.6),
            &[
                hole(Kind::Glazed, &[6.35], 0.45, [0.0, 2.1]),
                sash(&[3.25], 0.46, [0.65, 2.45]).panes([2, 1]),
            ],
        ),
        (On::Left(1.7), &[sash(&[22.5], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (
            On::Right(7.9),
            &[sash(&[13.57, 16.73, 19.88, 23.03], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
        (On::Front(13.0), &[sash(&[0.85], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (On::Back(20.4), &[sash(&[0.85], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (
            On::Left(0.0),
            &[sash(&[14.85, 18.55], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.7, -0.2, 9.5, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.12),
            posts: &[[2.0, 0.1], [4.4, 0.1], [6.8, 0.1], [9.2, 0.1], [2.0, 1.9], [9.2, 1.9]],
            rails: &[
                &[[4.6, 0.1], [6.6, 0.1]],
                &[[7.0, 0.1], [9.0, 0.1]],
                &[[2.0, 0.3], [2.0, 1.7]],
                &[[9.2, 0.3], [9.2, 1.7]],
            ],
            steps: &[([3.2, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.55, 24.6, 7.15, 25.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.35, 25.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[10.2, -5.6], [12.6, -5.6], [12.6, 12.0], [10.2, 12.0]])],
        paths: &[(Mat::Concrete, &[[3.2, -1.7], [3.2, -5.1]], 1.4)],
        shrubs: &[
            ([9.9, -1.1], 0.5, 0.6, Mat::DarkLeaf),
            ([8.8, -2.2], 0.5, 0.8, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 0.61, Mat::DarkLeaf),
            ([8.8, -3.3], 0.5, 0.61, Mat::DarkLeaf),
            ([9.9, -3.3], 0.5, 0.63, Mat::DarkLeaf),
            ([7.7, -2.2], 0.5, 0.71, Mat::DarkLeaf),
            ([9.9, -2.2], 0.5, 0.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-527.5, 254.5, 2.0, 8.4],
            [-536.0, 256.0, 2.0, 4.1],
            [-541.0, 256.0, 2.0, 3.8],
        ],
        lot: &[
            [-539.5, 244.7],
            [-542.9, 245.2],
            [-543.8, 245.5],
            [-544.6, 246.0],
            [-545.3, 247.3],
            [-545.4, 248.2],
            [-544.1, 257.0],
            [-515.2, 254.1],
            [-515.2, 242.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
