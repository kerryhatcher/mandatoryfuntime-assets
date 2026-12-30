//! 260 Orange St: a tall blue house of about 1900 at the corner of Bond Street, with steep brown roofs over two storeys and an attic, high chimneys and a porch round its corner. The low house behind it is on the same lot.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0027"],
    address: "260 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards, white trim, steep brown roof with a gabled dormer, bay with a slanted window, white posts and rail, lawn, round shrubs, brick wall, lamp",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Brick walks round the house, red-brown roof, curved porch corner, hedge along Bond Street",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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
    also: &[Vec2::new(-876.3, -97.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-899.3, -89.4));

pub static HOME: Home = Home {
    at: [-910.37, -94.94, 75.9],
    floor: 38.58,
    coat: Coat {
        wall: C(0x8ba0b4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf2efe6),
        shutter: C(0x2a302e),
        roof: C(0x7a5a48),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 4.2, 14.3, 14.4], 7.6, 0.35, Crown::Hip(13.4)),
        Part::new([2.0, 2.3, 7.2, 4.2], 7.6, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 14.4, 4.6, 20.0], 3.0, 0.35, Crown::Shed(On::Right(0.0), 4.2)),
        Part::new([6.2, 14.4, 10.4, 16.4], 3.2, 0.35, Crown::Shed(On::Front(0.0), 4.4)),
        Part::new([2.37, 29.04, 9.96, 37.52], 3.15, 0.35, Crown::Deep(5.22)),
        Part::new(
            [7.11, 26.81, 9.62, 29.04],
            2.47,
            0.35,
            Crown::Shed(On::Right(0.0), 3.17),
        ),
        Part::new([1.7, 2.2, 7.5, 9.0], 7.6, 0.4, Crown::Deep(12.2)).on(7.2),
    ],
    walls: &[
        (
            On::Front(4.2),
            &[
                hole(Kind::Glazed, &[9.0], 0.48, [0.0, 2.15]),
                sash(&[12.53], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Back(14.4),
            &[
                sash(&[5.3, 12.35], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[2.49, 5.86, 9.24, 12.61], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[5.9, 9.3, 12.7], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.9, 9.3, 12.7], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(14.3),
            &[
                sash(&[5.9, 9.3, 12.7], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[13.3], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Front(2.3),
            &[
                sash(&[3.3, 5.9], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.3, 5.9], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Left(2.0),
            &[
                sash(&[3.25], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.25], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (On::Right(7.2), &[sash(&[3.25], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Back(20.0), &[hole(Kind::Glazed, &[2.3], 0.45, [0.0, 2.1])]),
        (On::Left(0.0), &[sash(&[15.8, 18.6], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(4.6), &[sash(&[15.8, 18.6], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Back(16.4), &[sash(&[8.3], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Left(6.2), &[sash(&[15.4], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(10.4), &[sash(&[15.4], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Front(29.04),
            &[
                hole(Kind::Garage, &[4.27], 1.25, [-1.31, 0.84]),
                hole(Kind::Garage, &[8.06], 1.25, [-1.31, 0.84]),
            ],
        ),
        (
            On::Front(26.81),
            &[hole(Kind::Garage, &[8.37], 1.0049999999999994, [-1.31, 0.84])],
        ),
        (On::Front(2.2), &[sash(&[3.9, 5.3], 0.38, [8.1, 9.7]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [7.2, 1.2, 16.4, 4.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.1),
            posts: &[[7.5, 1.5], [10.37, 1.5], [13.23, 1.5], [16.1, 1.5], [16.1, 4.1]],
            rails: &[
                &[[10.57, 1.5], [13.03, 1.5]],
                &[[13.43, 1.5], [15.9, 1.5]],
                &[[16.1, 1.7], [16.1, 3.9]],
            ],
            steps: &[([9.0, 1.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.3, 4.2, 16.6, 12.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.1),
            posts: &[[16.3, 4.5], [16.3, 7.03], [16.3, 9.57], [16.3, 12.1], [14.6, 11.9]],
            rails: &[
                &[[16.3, 4.7], [16.3, 6.83]],
                &[[16.3, 7.23], [16.3, 9.37]],
                &[[16.3, 9.77], [16.3, 11.9]],
                &[[14.8, 11.9], [16.1, 11.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.5, 20.0, 3.1, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.3, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.0, 9.6],
            half: [0.5, 0.4],
            top: 15.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.6, 11.6],
            half: [0.5, 0.4],
            top: 14.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[&[[0.5, -1.6], [6.6, -1.6], [6.6, 0.6], [0.5, 0.6]]],
        paths: &[(Mat::RedPaver, &[[9.0, -0.3], [9.0, -14.45]], 1.6)],
        trees: &[
            [-901.5, -102.5, 5.0, 9.2],
            [-911.6, -84.0, 5.0, 9.0],
            [-911.0, -98.5, 4.5, 8.4],
            [-914.5, -92.5, 7.0, 7.4],
            [-921.5, -81.5, 4.5, 6.7],
            [-918.5, -97.0, 2.5, 6.7],
            [-871.5, -104.5, 3.0, 6.3],
            [-876.0, -105.5, 2.0, 6.7],
            [-886.0, -95.5, 2.0, 7.0],
            [-887.0, -102.0, 3.0, 4.8],
        ],
        lot: &[[-864.9, -108.0], [-931.2, -106.4], [-922.0, -74.9], [-861.2, -93.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
