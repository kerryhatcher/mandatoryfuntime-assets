//! 1105 Adams St: a great house of about 1887 in cream boards, with steep roofs in many gables, a deep porch on pairs of white columns and a railed balcony on its roof.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0390"],
    address: "1105 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, paired columns, balcony rail, red chimney with ivy and bays",
            known: Known::Seen,
            from: "Background of photos of 1119, looked at only",
        },
        Evidence {
            what: "The middle of the front, its door and windows, and the back",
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
    also: &[Vec2::new(-1311.2, 1289.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1291.1, 1285.4));

pub static HOME: Home = Home {
    at: [-1282.16, 1292.22, -90.8],
    floor: 27.77,
    coat: Coat {
        wall: C(0xe8e2c6),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf4f1e6),
        shutter: C(0x2a302e),
        roof: C(0x857567),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.3, 2.95, 13.3, 18.8], 6.9, 0.35, Crown::Hip(10.9)),
        Part::new([0.0, 18.8, 6.3, 20.5], 2.6, 0.35, Crown::Shed(On::Back(0.0), 4.2)),
        Part::new([-0.56, 25.19, 7.3, 32.89], 3.43, 0.12, Crown::Flat(0.0)),
        Part::new([4.0, 1.3, 8.2, 8.5], 7.0, 0.35, Crown::Deep(9.8)).on(4.3),
        Part::new([8.9, 12.0, 13.34, 18.84], 7.0, 0.3, Crown::Deep(9.6)).on(6.8),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[6.3], 0.48, [0.0, 2.15]),
                sash(&[1.93, 8.43, 11.68], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                sash(&[8.05, 11.55], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.93, 5.17, 8.43, 11.68], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[4.54, 7.71, 10.88, 14.05, 17.21], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.54, 7.71, 10.88, 14.05, 17.21], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[4.54, 7.71, 10.88, 14.05, 17.21], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[7.91, 11.02, 14.13, 17.24], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.5),
            &[
                hole(Kind::Glazed, &[4.72], 0.45, [0.0, 2.1]),
                sash(&[1.57], 0.42, [0.65, 2.25]).panes([2, 1]),
            ],
        ),
        (On::Left(0.0), &[sash(&[19.65], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (On::Right(6.3), &[sash(&[19.65], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (
            On::Front(25.19),
            &[
                hole(Kind::Garage, &[1.4], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[5.33], 1.25, [-0.65, 1.5]),
            ],
        ),
        (On::Front(1.3), &[sash(&[5.2, 7.0], 0.42, [4.7, 6.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.0, 13.3, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.18),
            posts: &[
                [0.6, 0.3],
                [3.08, 0.3],
                [5.25, 0.3],
                [7.35, 0.3],
                [8.04, 0.3],
                [10.52, 0.3],
                [13.0, 0.3],
                [0.6, 2.85],
            ],
            rails: &[
                &[[0.8, 0.3], [2.88, 0.3]],
                &[[3.28, 0.3], [5.05, 0.3]],
                &[[8.24, 0.3], [10.32, 0.3]],
                &[[10.72, 0.3], [12.8, 0.3]],
                &[[0.6, 0.5], [0.6, 2.65]],
            ],
            crest: &[&[[0.45, 2.85], [0.45, 0.15], [13.15, 0.15], [13.15, 2.85]]],
            steps: &[([6.3, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.3, 0.0, 16.7, 6.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.18),
            posts: &[[13.6, 0.3], [16.4, 0.3], [16.4, 3.3], [16.4, 6.3], [13.6, 6.1]],
            rails: &[
                &[[13.8, 0.3], [16.2, 0.3]],
                &[[16.4, 0.5], [16.4, 3.1]],
                &[[16.4, 3.5], [16.4, 6.1]],
                &[[13.8, 6.1], [16.2, 6.1]],
            ],
            crest: &[&[[13.45, 6.3], [13.45, 0.15], [16.55, 0.15], [16.55, 6.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.92, 20.5, 5.52, 21.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.72, 21.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [-0.15, 7.4],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x9a3f34),
        },
        Stack {
            at: [5.0, 13.2],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.3, -1.5], [6.3, -13.4]], 1.4)],
        shrubs: &[
            ([1.6, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([3.0, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([9.4, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([11.0, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([12.6, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([-0.6, 5.6], 0.8, 2.2, Mat::DarkLeaf),
        ],
        coolers: &[[-1.0, 8.4], [-1.0, 7.3]],
        trees: &[[-1308.5, 1281.5, 6.0, 20.9], [-1303.0, 1281.0, 2.0, 20.9]],
        lot: &[
            [-1278.3, 1277.0],
            [-1314.2, 1276.6],
            [-1314.3, 1294.0],
            [-1278.2, 1294.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
