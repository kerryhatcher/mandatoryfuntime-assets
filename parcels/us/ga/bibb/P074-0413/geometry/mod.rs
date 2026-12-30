//! 1602 Rembert Avenue: a tall narrow house of 1890 with steep gables at the corner of Linden Avenue.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0413"],
    address: "1602 Rembert Ave",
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

crate::home_detail!(Vec2::new(-1379.4, 1350.6));

pub static HOME: Home = Home {
    at: [-1375.18, 1340.12, 179.2],
    floor: 31.43,
    coat: Coat {
        wall: C(0xe4ddc8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7e8285),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.23, 2.4, 8.9, 12.7], 7.0, 0.35, Crown::Deep(11.0)),
        Part::new([1.23, 12.7, 8.9, 18.4], 3.4, 0.35, Crown::Deep(5.1)),
        Part::new([3.15, 18.4, 8.9, 21.3], 3.6, 0.35, Crown::Deep(5.1)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[3.15, 6.98], 0.46, [0.65, 2.75]),
                sash(&[5.07], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Back(12.7),
            &[
                sash(&[3.15, 6.98], 0.46, [4.25, 6.2]),
                sash(&[5.07], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Left(1.23),
            &[
                sash(&[4.12, 7.55, 10.98], 0.46, [0.65, 2.75]),
                sash(&[11.35], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(8.9),
            &[
                sash(&[4.12, 7.55, 10.98], 0.46, [0.65, 2.75]),
                sash(&[4.12, 7.55, 10.98], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Back(18.4), &[sash(&[2.13], 0.46, [0.65, 2.75])]),
        (On::Left(1.23), &[sash(&[14.12, 16.97], 0.46, [0.65, 2.75])]),
        (On::Right(8.9), &[sash(&[14.12, 16.97], 0.46, [0.65, 2.75])]),
        (
            On::Back(21.3),
            &[
                hole(Kind::Glazed, &[7.46], 0.45, [0.0, 2.1]),
                sash(&[4.59], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(3.15), &[sash(&[19.85], 0.46, [0.65, 2.75])]),
        (On::Right(8.9), &[sash(&[19.85], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 8.9, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [0.3, 0.3],
                [3.07, 0.3],
                [4.55, 0.3],
                [6.65, 0.3],
                [8.6, 0.3],
                [0.3, 2.3],
                [8.6, 2.3],
            ],
            rails: &[
                &[[0.5, 0.3], [2.87, 0.3]],
                &[[3.27, 0.3], [4.35, 0.3]],
                &[[6.85, 0.3], [8.4, 0.3]],
                &[[0.3, 0.5], [0.3, 2.1]],
                &[[8.6, 0.5], [8.6, 2.1]],
            ],
            steps: &[([5.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.4, 1.23, 10.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[0.3, 2.7], [0.3, 5.1], [0.3, 7.5], [0.3, 9.9], [0.93, 9.7]],
            rails: &[
                &[[0.3, 2.9], [0.3, 4.9]],
                &[[0.3, 5.3], [0.3, 7.3]],
                &[[0.3, 7.7], [0.3, 9.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.66, 21.3, 8.26, 22.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.46, 22.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-6.6, 24.0], [1.0, 24.0], [1.0, 28.6], [-6.6, 28.6]])],
        paths: &[(Mat::Concrete, &[[5.6, -1.5], [5.6, -7.65]], 1.4)],
        shrubs: &[([3.3, -1.1], 0.5, 0.78, Mat::DarkLeaf)],
        fences: &[(&[[2.6, 23.3], [2.7, 29.9], [10.2, 29.8]], 1.6, Fence::Boards)],
        trees: &[
            [-1388.5, 1361.0, 5.5, 15.5],
            [-1388.0, 1348.0, 2.5, 7.0],
            [-1376.5, 1367.0, 2.5, 5.1],
        ],
        lot: &[
            [-1373.2, 1332.2],
            [-1390.9, 1332.3],
            [-1390.8, 1371.5],
            [-1372.4, 1371.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
