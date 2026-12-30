//! 1044 Walnut Street: a house of 1890 under a dark hip roof with a gable at the front, behind an old wall.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0198"],
    address: "1044 Walnut St",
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

crate::home_detail!(Vec2::new(-823.4, -183.5));

pub static HOME: Home = Home {
    at: [-816.39, -190.07, 178.6],
    floor: 29.00,
    coat: Coat {
        wall: C(0xd9d5c8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4e5154),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.92, 2.6, 13.44, 12.37], 3.3, 0.35, Crown::Hip(6.5)),
        Part::new([8.22, 12.37, 13.71, 16.55], 3.0, 0.35, Crown::Deep(4.8)),
        Part::new([0.0, 6.97, 1.92, 12.37], 2.9, 0.35, Crown::Shed(On::Right(0.0), 3.8)),
        Part::new([4.2, 1.8, 8.9, 7.0], 3.32, 0.3, Crown::Deep(5.7)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[3.36, 9.12, 12.0], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(12.37), &[sash(&[3.47, 6.57], 0.46, [0.65, 2.55])]),
        (On::Left(1.92), &[sash(&[4.7], 0.46, [0.65, 2.55])]),
        (On::Right(13.44), &[sash(&[4.23, 7.48, 10.74], 0.46, [0.65, 2.55])]),
        (
            On::Back(16.55),
            &[
                hole(Kind::Glazed, &[12.34], 0.45, [0.0, 2.1]),
                sash(&[9.59], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(8.22), &[sash(&[14.46], 0.46, [0.65, 2.55])]),
        (On::Right(13.71), &[sash(&[14.46], 0.46, [0.65, 2.55])]),
        (On::Front(6.97), &[sash(&[0.96], 0.46, [0.65, 2.55])]),
        (On::Back(12.37), &[sash(&[0.96], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[8.32, 11.02], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [1.92, 0.1, 13.44, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [2.22, 0.4],
                [4.95, 0.4],
                [7.68, 0.4],
                [10.41, 0.4],
                [13.14, 0.4],
                [2.22, 2.5],
                [13.14, 2.5],
            ],
            rails: &[
                &[[2.42, 0.4], [4.75, 0.4]],
                &[[7.88, 0.4], [10.21, 0.4]],
                &[[10.61, 0.4], [12.94, 0.4]],
                &[[2.22, 0.6], [2.22, 2.3]],
                &[[13.14, 0.6], [13.14, 2.3]],
            ],
            steps: &[([6.4, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.54, 16.55, 13.14, 17.65],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.34, 17.65], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.4, 11.4],
        half: [0.5, 0.4],
        top: 7.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.4, -1.4], [6.4, -15.05]], 1.4)],
        shrubs: &[
            ([14.3, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([14.3, 1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([14.3, -1.1], 0.5, 1.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-815.5, -199.5, 7.0, 23.6],
            [-821.0, -173.0, 6.1, 19.1],
            [-819.5, -202.5, 2.5, 17.6],
            [-832.5, -199.5, 5.5, 16.0],
            [-831.5, -165.5, 4.0, 14.9],
            [-829.5, -160.0, 5.0, 14.7],
        ],
        lot: &[
            [-815.3, -204.1],
            [-834.2, -204.8],
            [-834.2, -158.9],
            [-817.2, -158.5],
            [-815.3, -197.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
