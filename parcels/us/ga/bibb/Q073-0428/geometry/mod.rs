//! 852 Tatnall St: a low house of 1957 in red brick with a small gable over its entrance and a strip of concrete for a drive.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0428"],
    address: "852 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red brick wall",
            known: Known::Seen,
            from: "Background of a photo of 864, looked at only",
        },
        Evidence {
            what: "The front, its windows, door and porch, and the back",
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

crate::home_detail!(Vec2::new(-1091.5, 1003.7));

pub static HOME: Home = Home {
    at: [-1102.24, 1000.63, 76.8],
    floor: 26.18,
    coat: Coat {
        wall: C(0x9a5140),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4a4d51),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.2, 1.8, 9.3, 15.7], 2.8, 0.35, Crown::Deep(4.5))],
    walls: &[
        (
            On::Front(1.8),
            &[
                hole(Kind::Glazed, &[4.7], 0.48, [0.0, 2.15]),
                sash(&[1.72, 7.78], 0.46, [0.65, 2.45]),
            ],
        ),
        (
            On::Back(15.7),
            &[
                hole(Kind::Glazed, &[4.75], 0.45, [0.0, 2.1]),
                sash(&[1.72, 7.78], 0.46, [0.65, 2.45]),
            ],
        ),
        (On::Left(0.2), &[sash(&[3.54, 7.01, 10.49, 13.96], 0.46, [0.65, 2.45])]),
        (On::Right(9.3), &[sash(&[3.54, 7.01, 10.49, 13.96], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [2.6, 0.1, 6.8, 1.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(3.9),
            post: Post::Square(0.12),
            posts: &[[2.9, 0.4], [6.5, 0.4], [2.9, 1.7], [6.5, 1.7]],
            rails: &[&[[2.9, 0.6], [2.9, 1.5]], &[[6.5, 0.6], [6.5, 1.5]]],
            steps: &[([4.7, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.95, 15.7, 5.55, 16.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.75, 16.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-2.4, -3.2], [-0.2, -3.2], [-0.2, 14.0], [-2.4, 14.0]])],
        paths: &[(Mat::Concrete, &[[4.7, -1.4], [4.7, -3.8]], 1.4)],
        trees: &[
            [-1084.0, 999.5, 2.5, 19.7],
            [-1071.0, 1000.5, 5.0, 18.7],
            [-1073.0, 993.0, 7.0, 17.0],
            [-1079.0, 997.0, 3.5, 16.5],
            [-1061.5, 1004.5, 3.5, 14.7],
            [-1103.5, 1008.0, 2.5, 10.8],
            [-1104.0, 1002.5, 2.0, 3.4],
        ],
        lot: &[
            [-1063.9, 991.3],
            [-1106.5, 995.1],
            [-1103.2, 1012.4],
            [-1057.4, 1003.8],
            [-1051.2, 1000.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
