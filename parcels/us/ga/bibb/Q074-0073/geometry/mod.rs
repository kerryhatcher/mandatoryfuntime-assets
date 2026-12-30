//! 1022 Walnut Street: a low house of 1920 under a grey hip roof with a flat white porch roof, high above the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0073"],
    address: "1022 Walnut St",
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
            what: "The flat white roof of the porch, the walk and the steps",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-733.9, -183.8));

pub static HOME: Home = Home {
    at: [-729.19, -193.34, -179.9],
    floor: 20.80,
    coat: Coat {
        wall: C(0xdfdccf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x85888b),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.23, 4.3, 9.18, 19.03], 3.6, 0.35, Crown::Hip(6.55))],
    walls: &[
        (
            On::Front(4.3),
            &[
                hole(Kind::Glazed, &[5.7], 0.48, [0.0, 2.15]),
                sash(&[1.72, 7.69], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(19.03),
            &[
                hole(Kind::Glazed, &[4.71], 0.45, [0.0, 2.1]),
                sash(&[1.72, 7.69], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.23),
            &[sash(&[5.77, 8.72, 11.66, 14.61, 17.56], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(9.18),
            &[sash(&[5.77, 8.72, 11.66, 14.61, 17.56], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.1, 9.3, 4.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[
                [0.4, 0.4],
                [3.27, 0.4],
                [4.65, 0.4],
                [6.75, 0.4],
                [9.0, 0.4],
                [0.4, 4.2],
                [9.0, 4.2],
            ],
            rails: &[
                &[[0.6, 0.4], [3.07, 0.4]],
                &[[3.47, 0.4], [4.45, 0.4]],
                &[[6.95, 0.4], [8.8, 0.4]],
                &[[0.4, 0.6], [0.4, 4.0]],
                &[[9.0, 0.6], [9.0, 4.0]],
            ],
            steps: &[([5.7, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.91, 19.03, 5.5, 20.13],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.71, 20.13], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.0, 17.1],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.7, -1.4], [5.7, -11.55]], 1.4)],
        fences: &[(&[[11.8, -1.6], [11.8, 4.4]], 1.6, Fence::Boards)],
        trees: &[
            [-735.0, -169.0, 4.5, 14.2],
            [-736.5, -195.6, 2.0, 10.9],
            [-740.5, -180.5, 2.0, 8.5],
            [-740.5, -186.0, 3.0, 7.9],
            [-740.5, -177.0, 1.5, 8.8],
        ],
        lot: &[
            [-732.2, -196.8],
            [-744.7, -196.8],
            [-744.8, -168.4],
            [-731.7, -167.8],
            [-731.9, -172.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
