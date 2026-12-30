//! 1564 Oglethorpe St: a house of 1900 with a tall middle, low white roofs over its porch and wings behind. Flats, by the row of machines beside it.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0376"],
    address: "1564 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1329.1, 1286.2));

pub static HOME: Home = Home {
    at: [-1318.79, 1276.53, -179.7],
    floor: 30.47,
    coat: Coat {
        wall: C(0xe4dfd2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7b7d80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.0, 2.45, 16.1, 13.0], 7.0, 0.35, Crown::Hip(10.2)),
        Part::new([3.0, 13.0, 16.1, 15.2], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([11.4, 15.2, 16.1, 21.5], 2.8, 0.35, Crown::Shed(On::Left(0.0), 4.2)),
        Part::new([0.0, 9.2, 3.0, 15.2], 3.1, 0.12, Crown::Flat(0.0)),
        Part::new([10.4, 2.4, 16.14, 12.0], 7.0, 0.35, Crown::Deep(9.9)).on(6.6),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[4.64, 11.19, 14.46], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.0),
            &[sash(&[4.64, 7.91, 11.19, 14.46], 0.46, [4.25, 6.2]).panes([2, 1])],
        ),
        (
            On::Left(3.0),
            &[
                sash(&[4.1, 7.4], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.21, 7.73, 11.24], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(16.1),
            &[
                sash(&[4.21, 7.73, 11.24], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.21, 7.73, 11.24], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Back(15.2),
            &[sash(&[4.37, 7.1, 9.83], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (On::Right(16.1), &[sash(&[14.1], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Back(21.5),
            &[
                hole(Kind::Glazed, &[14.93], 0.45, [0.0, 2.1]),
                sash(&[12.58], 0.46, [0.65, 2.45]).panes([2, 1]),
            ],
        ),
        (
            On::Left(11.4),
            &[sash(&[16.77, 19.93], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
        (
            On::Right(16.1),
            &[sash(&[16.77, 19.93], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
        (On::Front(9.2), &[sash(&[1.5], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Back(15.2), &[sash(&[1.5], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Left(0.0), &[sash(&[10.7, 13.7], 0.46, [0.65, 2.55]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [4.0, 0.0, 16.1, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [4.3, 0.3],
                [6.95, 0.3],
                [9.05, 0.3],
                [10.05, 0.3],
                [12.92, 0.3],
                [15.8, 0.3],
                [4.3, 2.35],
                [15.8, 2.35],
            ],
            rails: &[
                &[[4.5, 0.3], [6.75, 0.3]],
                &[[9.25, 0.3], [9.85, 0.3]],
                &[[10.25, 0.3], [12.73, 0.3]],
                &[[13.12, 0.3], [15.6, 0.3]],
                &[[4.3, 0.5], [4.3, 2.15]],
                &[[15.8, 0.5], [15.8, 2.15]],
            ],
            steps: &[([8.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.12, 21.5, 15.73, 22.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.93, 22.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.6, 10.8],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.0, -1.5], [8.0, -8.65]], 1.4)],
        coolers: &[[6.7, 16.3], [4.5, 16.3]],
        trees: &[[-1326.5, 1297.0, 4.5, 17.0]],
        lot: &[
            [-1318.1, 1276.5],
            [-1337.2, 1276.4],
            [-1336.1, 1309.2],
            [-1317.9, 1309.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
