//! 961 Walnut Street: a low cream house under a grey hip roof with a gable over its porch.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0081"],
    address: "961 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream boards, white double window with small panes, white doors, hanging lantern, white porch post and rail",
            known: Known::Seen,
            from: "Edge of a photo of the house next door in a listing of 2024",
        },
        Evidence {
            what: "Which window is where",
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

crate::home_detail!(Vec2::new(-626.0, -237.9));

pub static HOME: Home = Home {
    at: [-633.12, -228.42, 1.9],
    floor: 11.55,
    coat: Coat {
        wall: C(0xece4c6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x8a8b8c),
        door: C(0xf0eee6),
    },
    parts: &[Part::new([0.88, 2.4, 12.74, 17.7], 3.0, 0.35, Crown::Hip(5.3))],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.36, 5.33, 8.29, 11.26], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(17.7),
            &[
                hole(Kind::Glazed, &[5.33], 0.45, [0.0, 2.1]),
                sash(&[2.36, 8.29, 11.26], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.88),
            &[sash(&[3.93, 6.99, 10.05, 13.11, 16.17], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(12.74),
            &[sash(&[3.93, 6.99, 10.05, 13.11, 16.17], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.45, 0.0, 9.72, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(4.4),
            post: Post::Turned(0.09),
            posts: &[
                [3.75, 0.3],
                [5.55, 0.3],
                [7.65, 0.3],
                [9.42, 0.3],
                [3.75, 2.3],
                [9.42, 2.3],
            ],
            rails: &[
                &[[3.95, 0.3], [5.35, 0.3]],
                &[[7.85, 0.3], [9.22, 0.3]],
                &[[3.75, 0.5], [3.75, 2.1]],
                &[[9.42, 0.5], [9.42, 2.1]],
            ],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.53, 17.7, 6.13, 18.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.33, 18.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.5], [6.6, -9.15]], 1.4)],
        shrubs: &[
            ([2.3, 1.2], 0.8, 1.5, Mat::DarkLeaf),
            ([11.2, 1.2], 0.8, 1.5, Mat::DarkLeaf),
        ],
        coolers: &[[6.5, 18.4], [8.3, 18.5], [9.7, 18.7]],
        trees: &[[-632.0, -253.0, 3.5, 11.3]],
        lot: &[[-620.4, -262.0], [-637.8, -262.0], [-637.4, -226.1], [-621.6, -225.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
