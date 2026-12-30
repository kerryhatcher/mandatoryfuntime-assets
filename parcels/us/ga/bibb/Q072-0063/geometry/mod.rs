//! 1031 Walnut Street: a large house of 1865 with two storeys under a grey hip roof, with a porch across the front, now flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0063"],
    address: "1031 Walnut St",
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
            what: "The rooms: a listing tells of a flat with 2 bedrooms and wood floors, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-779.0, -238.1));

pub static HOME: Home = Home {
    at: [-787.45, -228.11, 0.2],
    floor: 19.09,
    coat: Coat {
        wall: C(0xe6e2d4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8c8e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.39, 2.7, 16.96, 13.2], 7.0, 0.35, Crown::Hip(11.1)),
        Part::new([0.39, 13.2, 15.75, 20.22], 2.9, 0.35, Crown::Hip(4.4)),
        Part::new([6.0, 2.6, 10.8, 8.0], 7.0, 0.35, Crown::Deep(9.9)).on(6.7),
    ],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[2.05, 5.36, 11.99, 15.3], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(13.2),
            &[sash(&[2.05, 5.36, 8.68, 11.99, 15.3], 0.46, [4.25, 6.2])],
        ),
        (
            On::Left(0.39),
            &[
                sash(&[4.45, 7.95, 11.45], 0.46, [0.65, 2.75]),
                sash(&[4.45, 7.95, 11.45], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(16.96),
            &[
                sash(&[4.45, 7.95, 11.45], 0.46, [0.65, 2.75]),
                sash(&[4.45, 7.95, 11.45], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(20.22),
            &[
                hole(Kind::Glazed, &[8.07], 0.45, [0.0, 2.1]),
                sash(&[1.93, 5.0, 11.14, 14.21], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.39), &[sash(&[14.95, 18.46], 0.46, [0.65, 2.55])]),
        (On::Right(15.75), &[sash(&[14.95, 18.46], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.39, 0.0, 15.75, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Doric(0.16),
            posts: &[
                [0.69, 0.3],
                [3.64, 0.3],
                [6.59, 0.3],
                [9.55, 0.3],
                [12.5, 0.3],
                [15.45, 0.3],
                [0.69, 2.6],
                [15.45, 2.6],
            ],
            rails: &[
                &[[0.89, 0.3], [3.44, 0.3]],
                &[[3.84, 0.3], [6.39, 0.3]],
                &[[9.75, 0.3], [12.3, 0.3]],
                &[[12.7, 0.3], [15.25, 0.3]],
                &[[0.69, 0.5], [0.69, 2.4]],
                &[[15.45, 0.5], [15.45, 2.4]],
            ],
            steps: &[([8.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.27, 20.22, 8.87, 21.32],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.07, 21.32], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.5, 4.4],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [15.3, 4.4],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.4, -1.5], [8.4, -8.4]], 1.4)],
        trees: &[
            [-786.5, -261.0, 2.0, 19.0],
            [-783.0, -259.5, 2.5, 18.5],
            [-781.0, -253.5, 3.5, 17.8],
            [-790.0, -256.0, 2.5, 17.0],
            [-784.0, -251.0, 2.5, 16.7],
        ],
        lot: &[
            [-772.2, -264.6],
            [-790.5, -265.1],
            [-790.5, -238.8],
            [-790.2, -229.8],
            [-772.8, -229.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1031",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.2, 2.7, 9.6, 13.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.39, 2.7, 7.2, 6.62],
        }, // living
        Section {
            level: 0,
            plan: [0.39, 6.62, 7.2, 10.07],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.39, 10.07, 7.2, 13.2],
        }, // bed
        Section {
            level: 0,
            plan: [9.6, 2.7, 16.96, 6.62],
        }, // living
        Section {
            level: 0,
            plan: [9.6, 6.62, 16.96, 10.07],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.6, 10.07, 16.96, 13.2],
        }, // bed
        Section {
            level: 1,
            plan: [7.2, 2.7, 9.6, 11.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.39, 2.7, 7.2, 6.62],
        }, // living
        Section {
            level: 1,
            plan: [0.39, 6.62, 7.2, 10.07],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.39, 10.07, 7.2, 13.2],
        }, // bed
        Section {
            level: 1,
            plan: [9.6, 2.7, 16.96, 6.62],
        }, // living
        Section {
            level: 1,
            plan: [9.6, 6.62, 16.96, 10.07],
        }, // kitchen
        Section {
            level: 1,
            plan: [9.6, 10.07, 16.96, 13.2],
        }, // bed
        Section {
            level: 1,
            plan: [7.2, 11.0, 9.6, 13.2],
        }, // store
    ],
};
