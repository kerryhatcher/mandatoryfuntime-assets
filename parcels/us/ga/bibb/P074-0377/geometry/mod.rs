//! 1580 Oglethorpe St: a long house of about 1900 with steep cross gables and two chimneys, let as flats, with its steps on the side street.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0377"],
    address: "1580 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1347.0, 1292.5));

pub static HOME: Home = Home {
    at: [-1356.02, 1277.65, 89.9],
    floor: 30.77,
    coat: Coat {
        wall: C(0xdedacb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x808285),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.5, 3.8, 14.6, 14.0], 5.2, 0.35, Crown::Hip(9.2)),
        Part::new(
            [14.6, 3.8, 26.4, 14.0],
            5.0,
            0.35,
            Crown::Deck([18.0, 7.0, 23.0, 11.0], 8.0),
        ),
        Part::new([5.0, 14.0, 10.2, 17.0], 2.9, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([19.8, 0.0, 24.8, 3.8], 4.8, 0.35, Crown::Deep(7.4)),
        Part::new([3.5, 1.7, 14.6, 3.8], 3.8, 0.35, Crown::Shed(On::Back(0.0), 5.0)),
    ],
    walls: &[
        (
            On::Back(14.0),
            &[
                sash(&[4.2, 12.35], 0.42, [0.65, 2.2]).panes([2, 1]),
                sash(&[4.2, 12.35], 0.42, [3.35, 4.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(3.5),
            &[
                sash(&[5.5, 8.9, 12.3], 0.42, [0.65, 2.2]).panes([2, 1]),
                sash(&[5.5, 8.9, 12.3], 0.42, [3.35, 4.75]).panes([2, 1]),
            ],
        ),
        (
            On::Front(3.8),
            &[
                hole(Kind::Glazed, &[17.0], 0.48, [0.0, 2.15]),
                sash(&[15.85, 18.35, 25.6], 0.42, [0.65, 2.1]).panes([2, 1]),
                sash(&[25.6], 0.42, [3.25, 4.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(14.0),
            &[
                sash(&[16.07, 19.02, 21.97, 24.92], 0.42, [0.65, 2.1]).panes([2, 1]),
                sash(&[16.07, 19.02, 21.97, 24.92], 0.42, [3.25, 4.55]).panes([2, 1]),
            ],
        ),
        (
            On::Right(26.4),
            &[
                sash(&[5.5, 8.9, 12.3], 0.42, [0.65, 2.1]).panes([2, 1]),
                sash(&[5.5, 8.9, 12.3], 0.42, [3.25, 4.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.0),
            &[
                hole(Kind::Glazed, &[8.9], 0.45, [0.0, 2.1]),
                sash(&[6.3], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (On::Left(5.0), &[sash(&[15.5], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Right(10.2), &[sash(&[15.5], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Front(0.0),
            &[
                sash(&[21.05, 23.55], 0.42, [0.65, 2.0]).panes([2, 1]),
                sash(&[21.05, 23.55], 0.42, [3.15, 4.35]).panes([2, 1]),
                sash(&[22.3], 0.36, [5.15, 6.23]).panes([2, 1]),
            ],
        ),
        (On::Back(3.8), &[sash(&[22.3], 0.36, [5.15, 6.23]).panes([2, 1])]),
        (On::Left(19.8), &[sash(&[1.9], 0.42, [0.65, 2.0]).panes([2, 1])]),
        (
            On::Right(24.8),
            &[
                sash(&[1.9], 0.42, [0.65, 2.0]).panes([2, 1]),
                sash(&[1.9], 0.42, [3.15, 4.35]).panes([2, 1]),
            ],
        ),
        (
            On::Front(1.7),
            &[sash(&[4.89, 7.66, 10.44, 13.21], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Left(3.5), &[sash(&[2.75], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(14.6), &[sash(&[2.75], 0.46, [0.65, 2.75]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [14.7, 1.4, 19.7, 3.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[15.0, 1.7], [15.95, 1.7], [18.05, 1.7], [19.4, 1.7]],
            rails: &[&[[15.2, 1.7], [15.75, 1.7]], &[[18.25, 1.7], [19.2, 1.7]]],
            steps: &[([17.0, 1.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.1, 17.0, 9.7, 18.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.9, 18.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.3, 3.5, 6.7],
            y: [-0.06, 3.4],
            beam: 0.35,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.3, 2.6], [0.3, 6.4]],
            rails: &[&[[0.3, 2.8], [0.3, 6.2]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 9.4, 3.5, 13.6],
            y: [-0.06, 3.4],
            beam: 0.35,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.3, 9.7], [0.3, 13.3]],
            rails: &[&[[0.3, 9.9], [0.3, 13.1]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.4, 5.0],
            half: [0.5, 0.4],
            top: 10.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.2, 11.9],
            half: [0.5, 0.4],
            top: 10.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[4.0, -1.6], [26.0, -1.6]], 1.4)],
        coolers: &[[15.6, 15.9], [17.1, 15.9], [19.1, 15.9]],
        trees: &[[-1337.5, 1278.5, 7.0, 17.9], [-1347.5, 1309.0, 3.5, 14.7]],
        lot: &[
            [-1337.2, 1276.4],
            [-1356.7, 1276.3],
            [-1356.4, 1309.4],
            [-1336.1, 1309.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
