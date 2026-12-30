//! 962 Walnut Street: a tall narrow house under a steep grey hip roof, with a low porch across the front.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0065"],
    address: "962 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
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

crate::home_detail!(Vec2::new(-623.8, -183.8));

pub static HOME: Home = Home {
    at: [-619.05, -194.16, -179.2],
    floor: 10.36,
    coat: Coat {
        wall: C(0xc9cfc9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x707376),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 2.45, 8.98, 13.65], 6.3, 0.35, Crown::Hip(10.7)),
        Part::new([1.25, 13.65, 8.98, 19.07], 2.7, 0.35, Crown::Shed(On::Front(0.0), 4.5)),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15]),
                sash(&[4.54, 7.5], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[3.85, 6.65, 9.45, 12.25], 0.46, [0.65, 2.55]),
                sash(&[3.85, 6.65, 9.45, 12.25], 0.46, [3.9, 5.65]),
            ],
        ),
        (
            On::Right(8.98),
            &[
                sash(&[3.85, 6.65, 9.45, 12.25], 0.46, [0.65, 2.55]),
                sash(&[3.85, 6.65, 9.45, 12.25], 0.46, [3.9, 5.65]),
            ],
        ),
        (
            On::Back(19.07),
            &[
                hole(Kind::Glazed, &[7.05], 0.45, [0.0, 2.1]),
                sash(&[3.18], 0.46, [0.65, 2.35]),
            ],
        ),
        (On::Left(1.25), &[sash(&[15.01, 17.71], 0.46, [0.65, 2.35])]),
        (On::Right(8.98), &[sash(&[15.01, 17.71], 0.46, [0.65, 2.35])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.0, 8.98, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Turned(0.09),
            posts: &[
                [0.9, 0.3],
                [1.55, 0.3],
                [3.65, 0.3],
                [6.09, 0.3],
                [8.68, 0.3],
                [0.9, 2.35],
                [8.68, 2.35],
            ],
            rails: &[
                &[[3.85, 0.3], [5.89, 0.3]],
                &[[6.29, 0.3], [8.48, 0.3]],
                &[[0.9, 0.5], [0.9, 2.15]],
                &[[8.68, 0.5], [8.68, 2.15]],
            ],
            steps: &[([2.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.25, 19.07, 7.85, 20.17],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.05, 20.17], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.6, -1.5], [2.6, -9.9]], 1.4)],
        trees: &[
            [-625.5, -163.0, 7.0, 17.4],
            [-626.5, -173.0, 4.7, 17.2],
            [-623.0, -168.5, 6.0, 17.7],
            [-628.5, -204.0, 4.0, 6.3],
            [-628.5, -199.5, 4.5, 6.4],
        ],
        lot: &[
            [-620.3, -207.2],
            [-631.5, -207.2],
            [-631.7, -195.6],
            [-631.5, -160.6],
            [-631.6, -153.1],
            [-620.5, -152.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
