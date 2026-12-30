//! 1063 Walnut Street: a house of 1910 with two storeys under a grey hip roof, now four flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0093"],
    address: "1063 Walnut St",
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
            what: "The rooms: listings tell of four flats on two floors, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-884.5, -237.0));

pub static HOME: Home = Home {
    at: [-891.13, -227.34, -0.1],
    floor: 24.47,
    coat: Coat {
        wall: C(0xd8d5c9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x9a9c9d),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.75, 3.0, 12.24, 17.44], 6.0, 0.35, Crown::Hip(9.4))],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.5], 0.48, [0.0, 2.15]),
                sash(&[2.19, 5.06, 7.93, 10.8], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(17.44),
            &[
                hole(Kind::Glazed, &[7.93], 0.45, [0.0, 2.1]),
                sash(&[2.19, 5.06, 10.8], 0.46, [0.65, 2.55]),
                sash(&[2.19, 5.06, 7.93, 10.8], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Left(0.75),
            &[
                sash(&[4.44, 7.33, 10.22, 13.11, 16.0], 0.46, [0.65, 2.55]),
                sash(&[4.44, 7.33, 10.22, 13.11, 16.0], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Right(12.24),
            &[
                sash(&[4.44, 7.33, 10.22, 13.11, 16.0], 0.46, [0.65, 2.55]),
                sash(&[4.44, 7.33, 10.22, 13.11, 16.0], 0.46, [3.75, 5.5]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.75, 0.55, 12.24, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.17),
            posts: &[
                [1.05, 0.85],
                [3.77, 0.85],
                [5.45, 0.85],
                [7.55, 0.85],
                [9.22, 0.85],
                [11.94, 0.85],
                [1.05, 2.9],
                [11.94, 2.9],
            ],
            rails: &[
                &[[1.25, 0.85], [3.57, 0.85]],
                &[[3.97, 0.85], [5.25, 0.85]],
                &[[7.75, 0.85], [9.02, 0.85]],
                &[[9.42, 0.85], [11.74, 0.85]],
                &[[1.05, 1.05], [1.05, 2.7]],
                &[[11.94, 1.05], [11.94, 2.7]],
            ],
            steps: &[([6.5, 0.55], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.13, 17.44, 8.73, 18.54],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.93, 18.54], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.5, -0.95], [6.5, -7.6]], 1.4)],
        trees: &[
            [-895.5, -244.5, 6.5, 17.9],
            [-884.5, -256.5, 7.0, 16.7],
            [-893.5, -249.5, 7.0, 15.5],
            [-893.0, -235.5, 1.5, 4.7],
        ],
        lot: &[
            [-889.8, -261.9],
            [-894.2, -262.2],
            [-894.4, -258.7],
            [-896.0, -244.8],
            [-895.9, -229.9],
            [-896.2, -226.2],
            [-878.8, -226.1],
            [-880.2, -262.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1063",
    storeys: &[[0.0, 2.95], [3.3, 5.9]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.4, 3.0, 7.25, 17.44],
        }, // hall
        Section {
            level: 0,
            plan: [0.75, 3.0, 4.4, 7.98],
        }, // living
        Section {
            level: 0,
            plan: [0.75, 7.98, 4.4, 11.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.75, 11.7, 4.4, 13.79],
        }, // bath
        Section {
            level: 0,
            plan: [0.75, 13.79, 4.4, 17.44],
        }, // bed
        Section {
            level: 0,
            plan: [7.25, 3.0, 12.24, 7.98],
        }, // living
        Section {
            level: 0,
            plan: [7.25, 7.98, 12.24, 11.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.25, 11.7, 12.24, 13.79],
        }, // bath
        Section {
            level: 0,
            plan: [7.25, 13.79, 12.24, 17.44],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 3.0, 7.25, 15.24],
        }, // landing
        Section {
            level: 1,
            plan: [0.75, 3.0, 4.4, 7.98],
        }, // living
        Section {
            level: 1,
            plan: [0.75, 7.98, 4.4, 11.7],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.75, 11.7, 4.4, 13.79],
        }, // bath
        Section {
            level: 1,
            plan: [0.75, 13.79, 4.4, 17.44],
        }, // bed
        Section {
            level: 1,
            plan: [7.25, 3.0, 12.24, 7.98],
        }, // living
        Section {
            level: 1,
            plan: [7.25, 7.98, 12.24, 11.7],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.25, 11.7, 12.24, 13.79],
        }, // bath
        Section {
            level: 1,
            plan: [7.25, 13.79, 12.24, 17.44],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 15.24, 7.25, 17.44],
        }, // store
    ],
};
