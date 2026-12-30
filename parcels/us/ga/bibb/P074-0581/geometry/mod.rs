//! 1236 Johnson Avenue: a yellow house of 1900 under a great hipped roof with one small dormer of diamond panes, and a full porch on square white columns.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0581"],
    address: "1236 Johnson Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, dormer, porch, columns, rail, white door with lanterns, windows, brick steps with rails, walk, stones round the beds, crape myrtles",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Grey hipped roof, ribbed metal porch behind, second building, fences",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1428.9, 1481.7)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1462.2, 1479.8));

pub static HOME: Home = Home {
    at: [-1473.10, 1473.41, 89.1],
    floor: 32.80,
    coat: Coat {
        wall: C(0xe9cf78),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf7f6f0),
        shutter: C(0x2a302e),
        roof: C(0x8d9194),
        door: C(0xf0eee8),
    },
    parts: &[
        Part::new([0.0, 2.8, 12.3, 19.8], 4.0, 0.35, Crown::Hip(7.6)),
        Part::new([5.5, 19.8, 12.3, 22.8], 2.8, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([8.02, 34.7, 11.95, 47.77], 2.49, 0.35, Crown::Shed(On::Back(0.0), 4.52)),
        Part::new([4.51, 42.5, 8.02, 48.02], 2.47, 0.35, Crown::Shed(On::Back(0.0), 3.98)),
        Part::new([5.2, 4.2, 7.2, 7.4], 6.3, 0.25, Crown::Hip(7.0)).on(4.2),
    ],
    walls: &[
        (On::Front(2.8), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (On::Back(19.8), &[sash(&[1.35, 4.05], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.0),
            &[sash(&[4.5, 7.9, 11.3, 14.7, 18.1], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.3),
            &[sash(&[4.5, 7.9, 11.3, 14.7, 18.1], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[10.6], 0.45, [0.0, 2.1]),
                sash(&[7.2], 0.46, [0.65, 2.45]).panes([1, 1]),
            ],
        ),
        (On::Left(5.5), &[sash(&[21.3], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (On::Right(12.3), &[sash(&[21.3], 0.46, [0.65, 2.45]).panes([1, 1])]),
        (On::Front(34.7), &[hole(Kind::Garage, &[9.98], 1.25, [-0.65, 1.5])]),
        (On::Front(42.5), &[hole(Kind::Garage, &[6.26], 1.25, [-0.65, 1.5])]),
        (On::Front(2.8), &[sash(&[2.8, 9.6], 0.52, [0.4, 2.6])]),
        (On::Front(4.2), &[sash(&[6.2], 0.4, [5.4, 6.1]).panes([3, 3])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 12.3, 2.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.15),
            posts: &[
                [0.3, 0.3],
                [3.22, 0.3],
                [5.15, 0.3],
                [7.25, 0.3],
                [9.07, 0.3],
                [12.0, 0.3],
                [0.3, 2.7],
                [12.0, 2.7],
            ],
            rails: &[
                &[[0.5, 0.3], [3.02, 0.3]],
                &[[3.42, 0.3], [4.95, 0.3]],
                &[[7.45, 0.3], [8.88, 0.3]],
                &[[9.27, 0.3], [11.8, 0.3]],
                &[[0.3, 0.5], [0.3, 2.5]],
                &[[12.0, 0.5], [12.0, 2.5]],
            ],
            steps: &[([6.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.8, 22.8, 11.4, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.6, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.4, 8.2],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.2, -1.5], [6.2, -2.9]], 1.5)],
        fences: &[(&[[0.5, 30.9], [11.1, 30.7]], 1.6, Fence::Boards)],
        trees: &[[-1444.0, 1483.5, 6.0, 10.5]],
        lot: &[
            [-1425.3, 1471.8],
            [-1475.6, 1472.6],
            [-1475.5, 1486.9],
            [-1425.2, 1487.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "johnson_ave_1236",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.25, 2.8, 7.15, 19.8],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.8, 5.25, 7.24],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 7.24, 5.25, 11.99],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 11.99, 5.25, 15.5],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 15.5, 5.25, 17.45],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 17.45, 5.25, 19.8],
        }, // bath
        Section {
            level: 0,
            plan: [7.15, 2.8, 12.3, 6.6],
        }, // dining
        Section {
            level: 0,
            plan: [7.15, 6.6, 12.3, 10.58],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.15, 10.58, 12.3, 14.04],
        }, // bed
        Section {
            level: 0,
            plan: [7.15, 14.04, 12.3, 16.18],
        }, // bath
        Section {
            level: 0,
            plan: [7.15, 16.18, 12.3, 19.8],
        }, // bed
    ],
};
