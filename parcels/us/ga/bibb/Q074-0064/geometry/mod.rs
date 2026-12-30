//! 956 Walnut Street: a tall narrow house under a steep grey roof, with a low porch across the front and a small house behind.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0064"],
    address: "956 Walnut St",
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

crate::home_detail!(Vec2::new(-612.2, -184.2));

pub static HOME: Home = Home {
    at: [-607.54, -194.68, -179.9],
    floor: 9.34,
    coat: Coat {
        wall: C(0xcfd3cd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7b7d80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 3.2, 7.9, 14.15], 6.7, 0.35, Crown::Hip(10.0)),
        Part::new([1.17, 14.15, 7.9, 24.4], 3.0, 0.35, Crown::Deep(5.0)),
        Part::new([3.65, 32.58, 10.12, 39.45], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[1.4, 4.0], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(14.15), &[sash(&[1.4, 4.0, 6.6], 0.46, [4.1, 5.85])]),
        (
            On::Left(0.1),
            &[
                sash(&[4.57, 7.31, 10.04, 12.78], 0.46, [0.65, 2.55]),
                sash(&[4.57, 7.31, 10.04, 12.78], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Right(7.9),
            &[
                sash(&[4.57, 7.31, 10.04, 12.78], 0.46, [0.65, 2.55]),
                sash(&[4.57, 7.31, 10.04, 12.78], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Back(24.4),
            &[
                hole(Kind::Glazed, &[6.22], 0.45, [0.0, 2.1]),
                sash(&[2.85], 0.46, [0.65, 2.55]),
                sash(&[4.54], 0.36, [3.35, 4.1]),
            ],
        ),
        (On::Left(1.17), &[sash(&[15.86, 19.27, 22.69], 0.46, [0.65, 2.55])]),
        (On::Right(7.9), &[sash(&[15.86, 19.27, 22.69], 0.46, [0.65, 2.55])]),
        (On::Front(32.58), &[hole(Kind::Garage, &[6.88], 1.25, [-0.68, 1.47])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.0, 8.6, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[
                [0.6, 0.3],
                [3.17, 0.3],
                [4.55, 0.3],
                [6.65, 0.3],
                [8.3, 0.3],
                [0.6, 3.1],
                [8.3, 3.1],
            ],
            rails: &[
                &[[0.8, 0.3], [2.97, 0.3]],
                &[[3.37, 0.3], [4.35, 0.3]],
                &[[6.85, 0.3], [8.1, 0.3]],
                &[[0.6, 0.5], [0.6, 2.9]],
                &[[8.3, 0.5], [8.3, 2.9]],
            ],
            steps: &[([5.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.42, 24.4, 7.02, 25.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.22, 25.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -1.5], [5.6, -9.4]], 1.4)],
        lot: &[[-609.4, -203.1], [-620.2, -203.3], [-620.5, -152.9], [-609.4, -152.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
