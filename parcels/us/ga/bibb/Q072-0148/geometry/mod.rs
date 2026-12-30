//! 179 College Street: a long house of two storeys from about 1890, at the corner of Walnut Street.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0148"],
    address: "179 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, windows, doors and porch posts of all sides: no photo was found, so they follow the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 3 baths, but no plan or photo was found, so walls, doors and stair are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1160.0, -149.9)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1120.0, -159.0));

pub static HOME: Home = Home {
    at: [-1104.71, -155.75, -104.3],
    floor: 33.2,
    coat: Coat {
        wall: C(0xe4e0d2),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 5.0, 13.3, 28.7], 7.75, 0.4, Crown::Hip(10.7)),
        Part::new([8.3, 11.3, 15.0, 18.3], 7.75, 0.4, Crown::Wide(9.6)),
        Part::new([0.0, 8.6, 0.6, 12.5], 7.6, 0.1, Crown::Bare),
        Part::new([1.4, 53.5, 8.6, 60.0], 2.3, 0.1, Crown::Deep(3.4)),
    ],
    lumps: &[
        ([5.0, -1.9, 5.7, -0.3], -1.4, -0.1, C(0xe4e0d4)),
        ([8.2, -1.9, 8.9, -0.3], -1.4, -0.1, C(0xe4e0d4)),
    ],
    walls: &[
        (
            On::Front(5.0),
            &[
                sash(&[2.6, 4.2, 6.95, 9.8, 11.4], 0.48, [4.5, 6.4]),
                hole(Kind::Entrance, &[6.95], 0.5, [0.0, 2.3]),
                sash(&[2.6, 4.2, 9.8, 11.4], 0.48, [0.5, 2.6]),
            ],
        ),
        (
            On::Right(13.3),
            &[sash(&[6.8, 9.6], 0.48, [0.6, 2.6]), sash(&[6.8, 9.6], 0.48, [4.5, 6.4])],
        ),
        (
            On::Right(15.0),
            &[
                sash(&[12.8, 14.8, 16.8], 0.45, [0.6, 2.6]),
                sash(&[12.8, 14.8, 16.8], 0.45, [4.5, 6.4]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[20.83, 23.7, 26.57], 0.48, [0.6, 2.6]),
                sash(&[20.83, 23.7, 26.57], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[14.5, 17.5, 20.5, 23.5, 26.5], 0.48, [0.6, 2.6]),
                sash(&[14.5, 17.5, 20.5, 23.5, 26.5], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[9.78, 11.32], 0.42, [0.6, 2.6]),
                sash(&[9.78, 11.32], 0.42, [4.5, 6.4]),
            ],
        ),
        (
            On::Back(28.7),
            &[
                sash(&[3.17, 5.92, 8.68, 11.43], 0.48, [4.5, 6.4]),
                hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.1]),
                sash(&[3.6, 10.6], 0.48, [0.7, 2.5]),
            ],
        ),
        (On::Front(53.5), &[hole(Kind::Garage, &[5.0], 1.3, [-0.5, 1.6])]),
    ],
    porches: &[
        Porch {
            deck: [0.9, 0.3, 13.4, 5.0],
            y: [-0.06, 2.95],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Doric(0.16),
            posts: &[[1.3, 0.6], [4.0, 0.6], [5.2, 0.6], [8.6, 0.6], [9.9, 0.6], [13.0, 0.6]],
            rails: &[
                &[[1.5, 0.6], [3.8, 0.6]],
                &[[4.2, 0.6], [5.0, 0.6]],
                &[[8.8, 0.6], [9.7, 0.6]],
                &[[10.1, 0.6], [12.8, 0.6]],
                &[[1.3, 4.9], [1.3, 0.8]],
                &[[13.0, 0.8], [13.0, 4.9]],
            ],
            steps: &[([6.95, 0.3], On::Front(0.0), 2.5, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.2, 28.7, 8.6, 30.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.4, 30.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.0, 18.6],
            half: [0.35, 0.55],
            top: 10.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.4, 15.4],
            half: [0.35, 0.55],
            top: 10.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[1.0, -1.4], [5.0, -1.4], [5.0, 0.2], [1.0, 0.2]],
            &[[8.8, -1.4], [13.2, -1.4], [13.2, 0.2], [8.8, 0.2]],
            &[[8.4, 38.6], [15.6, 38.6], [15.6, 46.4], [8.4, 46.4]],
        ],
        paved: &[
            (Mat::Concrete, &[[7.4, 30.2], [15.6, 30.2], [15.6, 36.8], [7.4, 36.8]]),
            (Mat::RedPaver, &[[1.0, 30.2], [7.2, 30.2], [7.2, 36.6], [1.0, 36.6]]),
        ],
        paths: &[(Mat::Concrete, &[[6.95, -1.0], [6.95, -10.0]], 2.1)],
        hedges: &[
            (&[[1.4, -0.8], [4.1, -0.8]], 0.8, 0.8),
            (&[[9.7, -0.8], [12.8, -0.8]], 0.8, 0.8),
            (&[[16.0, 2.0], [16.2, 27.0]], 1.0, 1.6),
        ],
        walls: &[(&[[14.3, 37.1], [8.2, 36.9], [7.3, 35.4]], 0.3, 0.6, Mat::RedBrick)],
        coolers: &[[3.5, 34.2]],
        trees: &[
            [-1102.0, -157.5, 4.5, 21.6],
            [-1158.5, -157.5, 6.0, 10.8],
            [-1150.5, -147.5, 2.5, 7.7],
            [-1145.5, -147.5, 3.0, 7.6],
            [-1128.5, -168.5, 2.0, 5.3],
        ],
        lot: &[
            [-1101.9, -172.7],
            [-1168.0, -156.6],
            [-1163.3, -140.6],
            [-1097.8, -156.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_179",
    storeys: &[[0.0, 3.4], [3.8, 6.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 5.0, 8.3, 18.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.6, 5.0, 5.4, 13.0],
        }, // parlor
        Section {
            level: 0,
            plan: [8.3, 5.0, 13.3, 11.3],
        }, // living
        Section {
            level: 0,
            plan: [8.3, 11.3, 15.0, 18.3],
        }, // dining
        Section {
            level: 0,
            plan: [0.6, 13.0, 5.4, 19.1],
        }, // study
        Section {
            level: 0,
            plan: [5.4, 18.3, 13.3, 25.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.6, 19.1, 5.4, 28.7],
        }, // family
        Section {
            level: 0,
            plan: [5.4, 25.2, 9.2, 28.7],
        }, // laundry
        Section {
            level: 0,
            plan: [9.2, 25.2, 13.3, 28.7],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 8.6, 0.6, 12.5],
        }, // empty
        Section {
            level: 1,
            plan: [5.4, 5.0, 8.3, 18.3],
        }, // landing
        Section {
            level: 1,
            plan: [0.6, 5.0, 5.4, 13.0],
        }, // bed
        Section {
            level: 1,
            plan: [8.3, 5.0, 13.3, 11.3],
        }, // bed
        Section {
            level: 1,
            plan: [8.3, 11.3, 15.0, 18.3],
        }, // bed
        Section {
            level: 1,
            plan: [0.6, 13.0, 5.4, 16.0],
        }, // bath
        Section {
            level: 1,
            plan: [0.6, 16.0, 5.4, 22.0],
        }, // bath
        Section {
            level: 1,
            plan: [0.6, 22.0, 5.4, 28.7],
        }, // study
        Section {
            level: 1,
            plan: [5.4, 18.3, 13.3, 25.2],
        }, // bed
        Section {
            level: 1,
            plan: [5.4, 25.2, 13.3, 28.7],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 8.6, 0.6, 12.5],
        }, // empty
    ],
};
