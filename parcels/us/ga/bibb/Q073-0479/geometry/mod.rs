//! 1081 College Street: a house of 1900 with two storeys under a hip roof, behind large trees.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0479"],
    address: "1081 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of four flats on two floors, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1025.8, 1221.4));

pub static HOME: Home = Home {
    at: [-1018.81, 1226.06, -89.4],
    floor: 34.99,
    coat: Coat {
        wall: C(0xd3d5cb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x707376),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.1, 1.8, 9.61, 16.14], 6.8, 0.35, Crown::Hip(10.2))],
    walls: &[
        (
            On::Front(1.8),
            &[
                hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15]),
                sash(&[1.69, 4.85], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(16.14),
            &[
                hole(Kind::Glazed, &[4.85], 0.45, [0.0, 2.1]),
                sash(&[1.69, 8.03], 0.46, [0.65, 2.55]),
                sash(&[1.69, 4.85, 8.03], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[3.23, 6.1, 8.97, 11.84, 14.71], 0.46, [0.65, 2.55]),
                sash(&[3.23, 6.1, 8.97, 11.84, 14.71], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Right(9.61),
            &[
                sash(&[3.23, 6.1, 8.97, 11.84, 14.71], 0.46, [0.65, 2.55]),
                sash(&[3.23, 6.1, 8.97, 11.84, 14.71], 0.46, [4.15, 5.9]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, -0.4, 9.61, 1.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.14),
            posts: &[
                [0.4, -0.1],
                [3.37, -0.1],
                [5.85, -0.1],
                [7.95, -0.1],
                [9.31, -0.1],
                [0.4, 1.7],
                [9.31, 1.7],
            ],
            rails: &[
                &[[0.6, -0.1], [3.17, -0.1]],
                &[[3.57, -0.1], [5.65, -0.1]],
                &[[8.15, -0.1], [9.11, -0.1]],
                &[[0.4, 0.1], [0.4, 1.5]],
                &[[9.31, 0.1], [9.31, 1.5]],
            ],
            steps: &[([6.9, -0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.05, 16.14, 5.65, 17.24],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.85, 17.24], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.9, -1.9], [6.9, -10.55]], 1.4)],
        trees: &[
            [-1017.5, 1227.0, 4.4, 18.3],
            [-1035.0, 1227.5, 4.2, 12.8],
            [-1037.5, 1222.5, 2.5, 11.2],
        ],
        lot: &[
            [-1015.7, 1213.6],
            [-1047.8, 1213.6],
            [-1047.5, 1229.9],
            [-1015.5, 1229.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_1081",
    storeys: &[[0.0, 3.35], [3.7, 6.4]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.7, 1.8, 9.61, 16.14],
        }, // hall
        Section {
            level: 0,
            plan: [0.1, 1.8, 5.7, 6.75],
        }, // living
        Section {
            level: 0,
            plan: [0.1, 6.75, 5.7, 10.44],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.1, 10.44, 5.7, 12.51],
        }, // bath
        Section {
            level: 0,
            plan: [0.1, 12.51, 5.7, 16.14],
        }, // bed
        Section {
            level: 1,
            plan: [5.7, 1.8, 9.61, 13.94],
        }, // landing
        Section {
            level: 1,
            plan: [0.1, 1.8, 5.7, 6.75],
        }, // living
        Section {
            level: 1,
            plan: [0.1, 6.75, 5.7, 10.44],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.1, 10.44, 5.7, 12.51],
        }, // bath
        Section {
            level: 1,
            plan: [0.1, 12.51, 5.7, 16.14],
        }, // bed
        Section {
            level: 1,
            plan: [5.7, 13.94, 9.61, 16.14],
        }, // store
    ],
};
