//! 842 Tatnall St: a wide house of 1910 under a tall hip roof with a gabled dormer, on the corner of land beside the railroad.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0427"],
    address: "842 Tatnall St",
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

crate::home_detail!(Vec2::new(-1095.6, 985.6));

pub static HOME: Home = Home {
    at: [-1107.30, 979.03, 78.2],
    floor: 27.03,
    coat: Coat {
        wall: C(0xe4dfd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x44474b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.2, 2.8, 14.8, 17.2], 2.98, 0.02, Crown::Bare),
        Part::new([2.2, 0.2, 14.8, 17.2], 3.0, 0.35, Crown::Hip(7.2)).on(2.6),
        Part::new([0.2, 3.4, 2.2, 8.2], 2.9, 0.12, Crown::Flat(0.0)),
        Part::new([7.4, 2.4, 10.2, 7.0], 5.0, 0.3, Crown::Deep(6.4)).on(4.0),
    ],
    walls: &[
        (
            On::Front(2.8),
            &[
                hole(Kind::Glazed, &[8.8], 0.48, [0.0, 2.15]),
                sash(&[3.78, 6.93, 10.08, 13.23], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(17.2),
            &[
                hole(Kind::Glazed, &[10.08], 0.45, [0.0, 2.1]),
                sash(&[3.78, 6.93, 13.23], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.2), &[sash(&[9.7, 12.7, 15.7], 0.46, [0.65, 2.55])]),
        (
            On::Right(14.8),
            &[sash(&[4.24, 7.12, 10.0, 12.88, 15.76], 0.46, [0.65, 2.55])],
        ),
        (On::Front(3.4), &[sash(&[1.2], 0.46, [0.65, 2.55])]),
        (On::Back(8.2), &[sash(&[1.2], 0.46, [0.65, 2.55])]),
        (On::Left(0.2), &[sash(&[4.6, 7.0], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [2.2, 0.2, 14.8, 2.8],
            y: [-0.06, 2.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[
                [2.5, 0.5],
                [5.5, 0.5],
                [7.75, 0.5],
                [9.85, 0.5],
                [11.5, 0.5],
                [14.5, 0.5],
                [2.5, 2.7],
                [14.5, 2.7],
            ],
            rails: &[
                &[[2.7, 0.5], [5.3, 0.5]],
                &[[5.7, 0.5], [7.55, 0.5]],
                &[[10.05, 0.5], [11.3, 0.5]],
                &[[11.7, 0.5], [14.3, 0.5]],
                &[[2.5, 0.7], [2.5, 2.5]],
                &[[14.5, 0.7], [14.5, 2.5]],
            ],
            steps: &[([8.8, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.28, 17.2, 10.88, 18.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.08, 18.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Dirt, &[[16.0, -3.4], [18.2, -3.4], [18.2, 19.5], [16.0, 19.5]])],
        paths: &[(Mat::RedPaver, &[[8.8, -1.3], [8.8, -2.95]], 1.4)],
        trees: &[
            [-1075.0, 987.0, 6.0, 14.8],
            [-1098.0, 972.5, 4.5, 14.1],
            [-1081.5, 983.5, 1.5, 4.6],
        ],
        lot: &[
            [-1100.9, 970.8],
            [-1111.4, 968.9],
            [-1106.5, 995.1],
            [-1063.9, 991.3],
            [-1075.5, 984.1],
            [-1080.5, 981.2],
            [-1090.6, 975.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
