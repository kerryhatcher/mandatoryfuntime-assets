//! 867 Tatnall St: a house of 1920 in red brick with a steep gabled wing at its right and a low back.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0463"],
    address: "867 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red brick, side windows and the red-brown boards of the back gable",
            known: Known::Seen,
            from: "Background of photos of 853, looked at only",
        },
        Evidence {
            what: "The front, its porch, windows and door",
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

crate::home_detail!(Vec2::new(-1128.7, 1029.9));

pub static HOME: Home = Home {
    at: [-1119.69, 1033.59, -97.7],
    floor: 26.23,
    coat: Coat {
        wall: C(0x96493a),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a5b4c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([6.9, 0.0, 11.6, 15.0], 3.2, 0.35, Crown::Deep(5.9)),
        Part::new([0.4, 3.2, 6.9, 9.4], 3.2, 0.35, Crown::Wide(5.7)),
        Part::new([0.4, 9.4, 6.9, 15.4], 3.3, 0.12, Crown::Flat(0.0)),
        Part::new([0.5, 15.4, 5.2, 19.2], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[8.07, 10.43], 0.46, [0.65, 2.55]),
                sash(&[9.25], 0.36, [3.55, 4.65]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[8.07, 10.43], 0.46, [0.65, 2.55]),
                sash(&[9.25], 0.36, [3.55, 4.65]),
            ],
        ),
        (On::Left(6.9), &[sash(&[1.5], 0.46, [0.65, 2.55])]),
        (
            On::Right(11.6),
            &[sash(&[1.5, 4.5, 7.5, 10.5, 13.5], 0.46, [0.65, 2.55])],
        ),
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[2.02], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[4.75, 7.85], 0.46, [0.65, 2.55]),
                sash(&[6.3], 0.36, [3.55, 4.58]),
            ],
        ),
        (On::Right(6.9), &[sash(&[6.3], 0.36, [3.55, 4.58])]),
        (On::Back(15.4), &[sash(&[6.05], 0.46, [0.65, 2.55])]),
        (On::Left(0.4), &[sash(&[10.9, 13.9], 0.46, [0.65, 2.55])]),
        (
            On::Back(19.2),
            &[
                hole(Kind::Glazed, &[4.03], 0.45, [0.0, 2.1]),
                sash(&[1.68], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.5), &[sash(&[17.3], 0.46, [0.65, 2.55])]),
        (On::Right(5.2), &[sash(&[17.3], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 6.9, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.7, 0.3], [3.65, 0.3], [6.6, 0.3], [0.7, 3.1]],
            rails: &[&[[0.9, 0.3], [3.45, 0.3]], &[[0.7, 0.5], [0.7, 2.9]]],
            steps: &[([5.0, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.23, 19.2, 4.83, 20.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.03, 20.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.0, -1.5], [5.0, -4.4]], 1.4)],
        coolers: &[[-0.5, 11.8]],
        lot: &[
            [-1154.2, 1027.7],
            [-1153.1, 1036.5],
            [-1151.8, 1043.8],
            [-1136.1, 1041.2],
            [-1114.5, 1038.5],
            [-1116.9, 1022.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
