//! 555 Arlington Place: a low office in a ring of dark roofs round a flat middle, with car parks in front and behind.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0286"],
    address: "555 Arlington Pl",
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

crate::home_detail!(Vec2::new(-1092.2, 589.4));

pub static HOME: Home = Home {
    at: [-1076.15, 591.35, -104.6],
    floor: 29.69,
    coat: Coat {
        wall: C(0x9a5a45),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d4f52),
        door: C(0x3a2a22),
    },
    parts: &[Part::new(
        [0.0, 1.4, 14.3, 29.2],
        3.1,
        0.35,
        Crown::Deck([1.6, 8.8, 9.4, 23.2], 5.2),
    )],
    walls: &[
        (
            On::Front(1.4),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.43, 7.15, 10.01, 12.87], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(29.2),
            &[
                hole(Kind::Glazed, &[7.15], 0.45, [0.0, 2.1]),
                sash(&[1.43, 4.29, 10.01, 12.87], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(
                &[2.94, 6.03, 9.12, 12.21, 15.3, 18.39, 21.48, 24.57, 27.66],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Right(14.3),
            &[sash(
                &[2.94, 6.03, 9.12, 12.21, 15.3, 18.39, 21.48, 24.57, 27.66],
                0.46,
                [0.65, 2.55],
            )],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.5, 0.0, 6.6, 1.4],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[3.8, 0.3], [6.3, 0.3], [3.8, 1.3], [6.3, 1.3]],
            rails: &[&[[3.8, 0.5], [3.8, 1.1]], &[[6.3, 0.5], [6.3, 1.1]]],
            steps: &[([5.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.35, 29.2, 7.95, 30.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.15, 30.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[7.0, -16.8], [14.6, -16.8], [14.6, -3.4], [7.0, -3.4]]),
            (Mat::Asphalt, &[[-1.0, 31.6], [15.0, 31.6], [15.0, 53.4], [-1.0, 53.4]]),
        ],
        paths: &[
            (Mat::Concrete, &[[5.0, -1.5], [5.0, -19.9]], 2.0),
            (Mat::WhitePaint, &[[-0.6, 52.8], [-0.6, 47.8]], 0.1),
            (Mat::WhitePaint, &[[1.93, 52.8], [1.93, 47.8]], 0.1),
            (Mat::WhitePaint, &[[4.47, 52.8], [4.47, 47.8]], 0.1),
            (Mat::WhitePaint, &[[7.0, 52.8], [7.0, 47.8]], 0.1),
            (Mat::WhitePaint, &[[9.53, 52.8], [9.53, 47.8]], 0.1),
            (Mat::WhitePaint, &[[12.07, 52.8], [12.07, 47.8]], 0.1),
            (Mat::WhitePaint, &[[14.6, 52.8], [14.6, 47.8]], 0.1),
        ],
        trees: &[
            [-1073.0, 599.0, 7.0, 20.1],
            [-1093.5, 603.5, 7.0, 18.1],
            [-1088.0, 601.0, 7.0, 17.8],
            [-1064.5, 596.5, 6.0, 17.1],
            [-1114.5, 610.0, 7.0, 12.4],
            [-1123.0, 588.0, 5.0, 10.4],
            [-1107.5, 594.5, 2.5, 9.4],
            [-1109.0, 589.5, 1.5, 12.2],
            [-1106.5, 599.0, 1.5, 9.8],
            [-1110.0, 585.5, 1.5, 9.9],
            [-1129.5, 589.6, 4.0, 5.6],
        ],
        lot: &[[-1063.3, 572.0], [-1132.3, 590.3], [-1125.8, 614.5], [-1056.8, 596.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
