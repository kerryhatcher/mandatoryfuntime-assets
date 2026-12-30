//! 1483 Oglethorpe St: a house of 1932 with two full storeys under a broad hip roof with panels for the sun, and a white porch across its front that swings out in a half round. It was a stop of the Holiday Tour of Homes of December 2026.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0371"],
    address: "1483 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Plan of the bowed porch, white flat roof, solar panels, brick chimney, rail behind the house, garage",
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

crate::home_detail!(Vec2::new(-1234.1, 1225.8));

pub static HOME: Home = Home {
    at: [-1244.42, 1236.14, 1.1],
    floor: 28.78,
    coat: Coat {
        wall: C(0xeae6db),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf6f4ee),
        shutter: C(0x2a302e),
        roof: C(0xa3a5a4),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 3.9, 18.2, 16.0], 8.0, 0.35, Crown::Hip(11.8)),
        Part::new([6.2, 16.0, 15.5, 27.1], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new(
            [-7.45, 30.57, -6.0, 36.31],
            1.8,
            0.35,
            Crown::Shed(On::Front(0.0), 6.06),
        ),
        Part::new([-6.0, 30.57, 7.06, 36.31], 2.55, 0.35, Crown::Wide(3.39)),
        Part::new([-7.29, 26.1, -1.42, 30.57], 2.15, 0.35, Crown::Deep(3.4)),
    ],
    walls: &[
        (
            On::Front(3.9),
            &[
                hole(Kind::Glazed, &[10.1], 0.48, [0.0, 2.15]),
                sash(&[1.52, 4.55, 7.58, 13.65, 16.68], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (
            On::Back(16.0),
            &[
                sash(&[1.5, 4.5, 16.8], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[1.52, 4.55, 7.58, 10.62, 13.65, 16.68], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.41, 8.44, 11.46, 14.49], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[5.41, 8.44, 11.46, 14.49], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(18.2),
            &[
                sash(&[5.41, 8.44, 11.46, 14.49], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[5.41, 8.44, 11.46, 14.49], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Back(27.1),
            &[
                hole(Kind::Glazed, &[10.85], 0.45, [0.0, 2.1]),
                sash(&[7.75, 13.95], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(6.2),
            &[sash(&[17.39, 20.16, 22.94, 25.71], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Right(15.5),
            &[sash(&[17.39, 20.16, 22.94, 25.71], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(30.57),
            &[
                hole(Kind::Garage, &[-3.82], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[0.53], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[4.88], 1.25, [-0.65, 1.5]),
            ],
        ),
        (On::Front(26.1), &[hole(Kind::Garage, &[-4.36], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [1.2, 1.2, 17.2, 3.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.18),
            posts: &[
                [1.5, 1.5],
                [4.07, 1.5],
                [6.63, 1.5],
                [9.05, 1.5],
                [11.15, 1.5],
                [11.77, 1.5],
                [14.33, 1.5],
                [16.9, 1.5],
                [1.5, 3.8],
                [16.9, 3.8],
            ],
            rails: &[
                &[[1.7, 1.5], [3.87, 1.5]],
                &[[4.27, 1.5], [6.43, 1.5]],
                &[[6.83, 1.5], [8.85, 1.5]],
                &[[11.97, 1.5], [14.13, 1.5]],
                &[[14.53, 1.5], [16.7, 1.5]],
                &[[1.5, 1.7], [1.5, 3.6]],
                &[[16.9, 1.7], [16.9, 3.6]],
            ],
            steps: &[([10.1, 1.2], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.05, 27.1, 11.65, 28.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.85, 28.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [13.4, 14.6],
        half: [0.5, 0.4],
        top: 12.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Stone, &[[10.1, -0.3], [10.1, -16.45]], 1.4)],
        trees: &[
            [-1223.5, 1212.0, 7.0, 17.3],
            [-1249.5, 1218.0, 3.0, 17.5],
            [-1248.5, 1222.5, 4.0, 16.4],
            [-1228.0, 1246.0, 6.0, 14.7],
            [-1231.0, 1201.0, 4.0, 12.6],
            [-1248.0, 1232.0, 6.2, 11.2],
            [-1223.5, 1227.5, 2.5, 7.5],
        ],
        lot: &[
            [-1223.0, 1200.2],
            [-1251.2, 1201.1],
            [-1249.8, 1248.5],
            [-1223.0, 1247.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
