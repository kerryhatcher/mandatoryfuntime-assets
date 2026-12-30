//! 1658 Lawton Avenue: a house with steep gables, mostly under large trees.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0578"],
    address: "1658 Lawton Ave",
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
            what: "Roof under the trees: the lidar reaches only parts of it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1431.3, 1441.3));

pub static HOME: Home = Home {
    at: [-1425.04, 1433.04, 178.7],
    floor: 31.63,
    coat: Coat {
        wall: C(0xdcdccf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7c7f80),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.57, 2.2, 12.7, 14.5], 4.4, 0.35, Crown::Hip(9.4))],
    walls: &[
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15]),
                sash(&[2.09, 5.12, 11.18], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(14.5),
            &[
                hole(Kind::Glazed, &[8.15], 0.45, [0.0, 2.1]),
                sash(&[2.09, 5.12, 11.18], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.57), &[sash(&[3.74, 6.81, 9.89, 12.96], 0.46, [0.65, 2.75])]),
        (On::Right(12.7), &[sash(&[3.74, 6.81, 9.89, 12.96], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [5.0, 0.0, 12.1, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[5.3, 0.3], [8.55, 0.3], [11.8, 0.3], [5.3, 2.1], [11.8, 2.1]],
            rails: &[
                &[[8.75, 0.3], [11.6, 0.3]],
                &[[5.3, 0.5], [5.3, 1.9]],
                &[[11.8, 0.5], [11.8, 1.9]],
            ],
            steps: &[([7.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.35, 14.5, 8.95, 15.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.15, 15.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.5, 9.7],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        shrubs: &[([3.3, 0.0], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[[-1440.0, 1453.0, 7.0, 26.0], [-1427.5, 1465.5, 5.0, 20.7]],
        lot: &[
            [-1423.5, 1430.5],
            [-1441.2, 1430.6],
            [-1440.5, 1467.3],
            [-1423.1, 1467.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1658",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.45, 2.2, 8.8, 14.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.57, 2.2, 6.45, 6.14],
        }, // living
        Section {
            level: 0,
            plan: [0.57, 6.14, 6.45, 9.21],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.57, 9.21, 6.45, 11.35],
        }, // bath
        Section {
            level: 0,
            plan: [0.57, 11.35, 6.45, 14.5],
        }, // bed
        Section {
            level: 0,
            plan: [8.8, 2.2, 12.7, 5.79],
        }, // dining
        Section {
            level: 0,
            plan: [8.8, 5.79, 12.7, 9.2],
        }, // bed
        Section {
            level: 0,
            plan: [8.8, 9.2, 12.7, 11.08],
        }, // bath
        Section {
            level: 0,
            plan: [8.8, 11.08, 12.7, 14.5],
        }, // bed
    ],
};
