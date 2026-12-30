//! 1533 Oglethorpe St: a house of 1928 with a plain ridged roof, a porch in front and a wide deck behind with a long stair down to a paved garden.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0353"],
    address: "1533 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Deck with its furniture, stair, paved terrace with a bed on the plan of a cross, dark fences",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-1300.1, 1235.0));

pub static HOME: Home = Home {
    at: [-1306.63, 1243.99, -0.3],
    floor: 27.22,
    coat: Coat {
        wall: C(0xdcdcd4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86888a),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 3.1, 11.55, 18.4], 4.7, 0.35, Crown::Deep(7.2))],
    walls: &[
        (
            On::Front(3.1),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[1.44, 4.33, 10.11], 0.42, [0.65, 1.95]),
                sash(&[1.8], 0.42, [3.1, 4.25]),
                sash(&[5.78], 0.36, [5.05, 6.08]),
            ],
        ),
        (
            On::Back(18.4),
            &[
                hole(Kind::Glazed, &[7.22], 0.45, [0.0, 2.1]),
                sash(&[1.44, 4.33, 10.11], 0.42, [0.65, 1.95]),
                sash(&[1.44, 4.33, 7.22, 10.11], 0.42, [3.1, 4.25]),
                sash(&[5.78], 0.36, [5.05, 6.08]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.63, 7.69, 10.75, 13.81, 16.87], 0.42, [0.65, 1.95]),
                sash(&[4.63, 7.69, 10.75, 13.81, 16.87], 0.42, [3.1, 4.25]),
            ],
        ),
        (
            On::Right(11.55),
            &[
                sash(&[4.63, 7.69, 10.75, 13.81, 16.87], 0.42, [0.65, 1.95]),
                sash(&[4.63, 7.69, 10.75, 13.81, 16.87], 0.42, [3.1, 4.25]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.7, 0.0, 11.0, 3.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.6),
            post: Post::Square(0.12),
            posts: &[
                [4.0, 0.3],
                [6.55, 0.3],
                [8.65, 0.3],
                [10.7, 0.3],
                [4.0, 3.0],
                [10.7, 3.0],
            ],
            rails: &[
                &[[4.2, 0.3], [6.35, 0.3]],
                &[[8.85, 0.3], [10.5, 0.3]],
                &[[4.0, 0.5], [4.0, 2.8]],
                &[[10.7, 0.5], [10.7, 2.8]],
            ],
            steps: &[([7.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.8, 18.6, 11.5, 25.0],
            y: [-0.08, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[
                &[[0.95, 18.8], [0.95, 24.8]],
                &[[0.95, 24.8], [11.35, 24.8]],
                &[[11.35, 18.8], [11.35, 24.8]],
            ],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.6, -1.5], [7.6, -8.65]], 1.4)],
        lot: &[
            [-1299.1, 1204.6],
            [-1309.6, 1204.8],
            [-1308.8, 1246.3],
            [-1291.9, 1245.9],
            [-1292.8, 1217.6],
            [-1298.8, 1217.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
