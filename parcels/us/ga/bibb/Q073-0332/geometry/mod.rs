//! 1395 Forsyth St: a sage-green house with two small dormers and a porch on square posts.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0332"],
    address: "1395 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Two dormers, square posts and brick base",
            known: Known::Seen,
            from: "Photo of the county assessor of 2023",
        },
        Evidence {
            what: "Hip roof and rear paving",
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

crate::home_detail!(Vec2::new(-1148.5, 813.7));

pub static HOME: Home = Home {
    at: [-1152.03, 823.19, -14.1],
    floor: 23.65,
    coat: Coat {
        wall: C(0xbcc7af),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.52, 3.2, 10.06, 17.25], 7.6, 0.35, Crown::Hip(9.8)),
        Part::new([2.11, 17.25, 10.06, 18.85], 3.5, 0.12, Crown::Flat(0.0)),
        Part::new([1.9, 4.45, 4.3, 7.85], 8.95, 0.2, Crown::Deep(9.73)).on(7.75),
        Part::new([6.3, 4.45, 8.7, 7.85], 8.95, 0.2, Crown::Deep(9.73)).on(7.75),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.11, 5.29, 8.47], 0.46, [0.65, 2.75]).panes([3, 1]),
            ],
        ),
        (
            On::Back(17.25),
            &[
                sash(&[1.22], 0.46, [0.65, 2.75]).panes([3, 1]),
                sash(&[2.11, 5.29, 8.47], 0.46, [4.5, 6.45]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.52),
            &[
                sash(&[4.61, 7.42, 10.23, 13.04, 15.84], 0.46, [0.65, 2.75]).panes([3, 1]),
                sash(&[4.61, 7.42, 10.23, 13.04, 15.84], 0.46, [4.5, 6.45]).panes([3, 1]),
            ],
        ),
        (
            On::Right(10.06),
            &[
                sash(&[4.61, 7.42, 10.23, 13.04, 15.84], 0.46, [0.65, 2.75]).panes([3, 1]),
                sash(&[4.61, 7.42, 10.23, 13.04, 15.84], 0.46, [4.5, 6.45]).panes([3, 1]),
            ],
        ),
        (
            On::Back(18.85),
            &[
                hole(Kind::Glazed, &[3.44], 0.45, [0.0, 2.1]),
                sash(&[6.08, 8.74], 0.46, [0.65, 2.75]).panes([3, 1]),
            ],
        ),
        (On::Left(2.11), &[sash(&[18.05], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (On::Right(10.06), &[sash(&[18.05], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (On::Front(4.45), &[sash(&[3.1], 0.4, [8.08, 8.85]).panes([2, 1])]),
        (On::Front(4.45), &[sash(&[7.5], 0.4, [8.08, 8.85]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.52, 0.0, 10.06, 3.2],
            y: [-0.06, 3.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.82, 0.3],
                [3.8, 0.3],
                [5.55, 0.3],
                [7.65, 0.3],
                [9.76, 0.3],
                [0.82, 3.1],
                [9.76, 3.1],
            ],
            rails: &[
                &[[1.02, 0.3], [3.6, 0.3]],
                &[[4.0, 0.3], [5.35, 0.3]],
                &[[7.85, 0.3], [9.56, 0.3]],
                &[[0.82, 0.5], [0.82, 2.9]],
                &[[9.76, 0.5], [9.76, 2.9]],
            ],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.64, 18.85, 4.24, 19.95],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.44, 19.95], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[0.0, 20.0], [10.0, 20.0], [10.0, 27.0], [0.0, 27.0]])],
        paths: &[(Mat::Concrete, &[[6.6, -1.5], [6.6, -7.65]], 1.4)],
        shrubs: &[
            ([1.1, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([2.2, -2.2], 0.5, 1.47, Mat::DarkLeaf),
            ([4.4, -2.2], 0.5, 0.99, Mat::DarkLeaf),
            ([11.0, 0.0], 0.5, 0.6, Mat::DarkLeaf),
            ([3.3, -2.2], 0.5, 1.03, Mat::DarkLeaf),
            ([0.0, -1.1], 0.5, 1.52, Mat::DarkLeaf),
            ([11.0, -1.1], 0.5, 0.6, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 1.16, Mat::DarkLeaf),
            ([2.2, -1.1], 0.5, 1.6, Mat::DarkLeaf),
        ],
        coolers: &[[10.8, 11.5]],
        trees: &[[-1151.3, 802.5, 2.5, 15.6]],
        lot: &[[-1145.4, 796.0], [-1158.4, 799.7], [-1151.1, 827.5], [-1136.6, 827.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
