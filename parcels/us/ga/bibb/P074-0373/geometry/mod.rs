//! 1457 Oglethorpe St: a large house of 1895 with a tall roof in many gables, a porch round its front and low wings behind. It is let as flats.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0373"],
    address: "1457 Oglethorpe St",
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
    also: &[Vec2::new(-1187.1, 1178.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1192.1, 1220.0));

pub static HOME: Home = Home {
    at: [-1201.41, 1235.27, 0.3],
    floor: 32.43,
    coat: Coat {
        wall: C(0xe7e1cf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xa49a86),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 4.5, 13.6, 19.4], 7.9, 0.35, Crown::Hip(13.2)),
        Part::new([0.5, 19.4, 13.6, 23.1], 4.0, 0.35, Crown::Shed(On::Front(0.0), 6.6)),
        Part::new([13.6, 16.8, 19.1, 29.1], 3.6, 0.35, Crown::Wide(6.7)),
        Part::new([3.2, 23.1, 13.6, 27.1], 3.1, 0.35, Crown::Shed(On::Front(0.0), 3.9)),
        Part::new([8.17, 53.85, 16.8, 61.81], 3.15, 0.35, Crown::Hip(4.3)),
        Part::new([16.8, 53.85, 19.7, 59.64], 2.03, 0.35, Crown::Shed(On::Left(0.0), 2.87)),
        Part::new([5.16, 52.4, 8.17, 56.15], 1.41, 0.35, Crown::Shed(On::Right(0.0), 2.05)),
        Part::new([9.3, 3.9, 13.7, 11.0], 7.9, 0.4, Crown::Deep(11.6)).on(4.4),
        Part::new([8.8, 9.0, 14.4, 14.4], 7.9, 0.35, Crown::Wide(11.8)).on(7.5),
    ],
    walls: &[
        (
            On::Front(4.5),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.14, 5.41, 8.69, 11.96], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[5.99, 8.97, 11.95, 14.93, 17.91], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[11.95, 14.93, 17.91], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (On::Right(13.7), &[sash(&[5.99, 8.97], 0.46, [4.5, 6.45]).panes([2, 1])]),
        (
            On::Right(13.6),
            &[
                sash(&[6.02, 9.07, 12.12, 15.17], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.99, 8.97, 11.95, 14.93, 17.91], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (On::Back(23.1), &[sash(&[1.8], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Left(0.5), &[sash(&[21.25], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Front(16.8),
            &[sash(&[14.97, 17.73], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Back(29.1),
            &[
                hole(Kind::Glazed, &[17.73], 0.45, [0.0, 2.1]),
                sash(&[14.97], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(13.6),
            &[
                sash(&[28.05], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[22.95], 0.36, [3.95, 5.05]).panes([2, 1]),
            ],
        ),
        (
            On::Right(19.1),
            &[
                sash(&[18.34, 21.41, 24.49, 27.56], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[22.95], 0.36, [3.95, 5.05]).panes([2, 1]),
            ],
        ),
        (
            On::Back(27.1),
            &[sash(&[4.93, 8.4, 11.87], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (On::Left(3.2), &[sash(&[25.1], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Front(53.85),
            &[
                hole(Kind::Garage, &[10.33], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[14.64], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(53.85),
            &[hole(Kind::Garage, &[18.25], 1.1999999999999993, [-0.65, 1.5])],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[10.6, 12.4], 0.44, [4.8, 6.7]).panes([2, 1]),
                sash(&[11.5], 0.4, [8.6, 9.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 1.9, 13.6, 4.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.12),
            posts: &[
                [0.8, 2.2],
                [3.3, 2.2],
                [5.55, 2.2],
                [7.65, 2.2],
                [8.3, 2.2],
                [10.8, 2.2],
                [13.3, 2.2],
                [0.8, 4.4],
                [13.3, 4.4],
            ],
            rails: &[
                &[[1.0, 2.2], [3.1, 2.2]],
                &[[3.5, 2.2], [5.35, 2.2]],
                &[[8.5, 2.2], [10.6, 2.2]],
                &[[11.0, 2.2], [13.1, 2.2]],
                &[[0.8, 2.4], [0.8, 4.2]],
                &[[13.3, 2.4], [13.3, 4.2]],
            ],
            steps: &[([6.6, 1.9], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [16.93, 29.1, 18.53, 30.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([17.73, 30.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, 0.4], [6.6, -18.25]], 1.4)],
        trees: &[
            [-1187.0, 1245.5, 7.0, 18.6],
            [-1190.5, 1187.5, 3.0, 15.3],
            [-1203.0, 1237.5, 4.5, 13.3],
            [-1203.0, 1193.5, 6.0, 9.7],
            [-1183.0, 1204.0, 3.0, 9.2],
        ],
        lot: &[
            [-1181.2, 1173.9],
            [-1205.6, 1173.8],
            [-1204.4, 1247.0],
            [-1180.3, 1246.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
