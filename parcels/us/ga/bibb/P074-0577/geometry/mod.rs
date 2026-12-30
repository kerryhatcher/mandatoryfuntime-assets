//! 1638 Lawton Avenue: a low house with two long gables side by side and a porch in front.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0577"],
    address: "1638 Lawton Ave",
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
            what: "The rooms: a listing tells of 4 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1414.1, 1440.7));

pub static HOME: Home = Home {
    at: [-1408.06, 1431.13, 178.9],
    floor: 32.22,
    coat: Coat {
        wall: C(0xd7d9c9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7d7f80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.35, 5.0, 12.5, 9.6], 3.6, 0.35, Crown::Wide(6.4)),
        Part::new([0.35, 9.6, 5.0, 18.9], 3.6, 0.35, Crown::Deep(6.3)),
        Part::new([7.6, 9.6, 12.5, 18.9], 3.6, 0.35, Crown::Deep(6.3)),
        Part::new([8.2, 0.6, 12.5, 5.0], 3.6, 0.35, Crown::Deep(6.0)),
    ],
    walls: &[
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.25], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(9.6), &[sash(&[6.15], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.35),
            &[sash(&[7.3], 0.46, [0.65, 2.75]), sash(&[7.3], 0.36, [3.95, 5.05])],
        ),
        (
            On::Right(12.5),
            &[sash(&[7.3], 0.46, [0.65, 2.75]), sash(&[7.3], 0.36, [3.95, 5.05])],
        ),
        (On::Front(9.6), &[sash(&[2.67], 0.36, [3.95, 5.05])]),
        (
            On::Back(18.9),
            &[
                sash(&[1.51, 3.84], 0.46, [0.65, 2.75]),
                sash(&[2.67], 0.36, [3.95, 5.05]),
            ],
        ),
        (On::Left(0.35), &[sash(&[11.15, 14.25, 17.35], 0.46, [0.65, 2.75])]),
        (On::Right(5.0), &[sash(&[11.15, 14.25, 17.35], 0.46, [0.65, 2.75])]),
        (On::Front(9.6), &[sash(&[10.05], 0.36, [3.95, 5.05])]),
        (
            On::Back(18.9),
            &[
                hole(Kind::Glazed, &[11.28], 0.45, [0.0, 2.1]),
                sash(&[8.82], 0.46, [0.65, 2.75]),
                sash(&[10.05], 0.36, [3.95, 5.05]),
            ],
        ),
        (On::Left(7.6), &[sash(&[11.15, 14.25, 17.35], 0.46, [0.65, 2.75])]),
        (On::Right(12.5), &[sash(&[11.15, 14.25, 17.35], 0.46, [0.65, 2.75])]),
        (
            On::Front(0.6),
            &[sash(&[10.35], 0.46, [0.65, 2.75]), sash(&[10.35], 0.36, [3.95, 4.92])],
        ),
        (On::Back(5.0), &[sash(&[10.35], 0.36, [3.95, 4.92])]),
        (On::Left(8.2), &[sash(&[2.8], 0.46, [0.65, 2.75])]),
        (On::Right(12.5), &[sash(&[2.8], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.35, 0.6, 8.2, 5.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[0.65, 0.9], [3.07, 0.9], [5.48, 0.9], [7.9, 0.9], [0.65, 4.9]],
            rails: &[
                &[[0.85, 0.9], [2.87, 0.9]],
                &[[3.27, 0.9], [5.28, 0.9]],
                &[[0.65, 1.1], [0.65, 4.7]],
            ],
            steps: &[([6.6, 0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.47, 18.9, 12.08, 20.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.28, 20.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.2, 7.3],
        half: [0.5, 0.4],
        top: 9.0,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        trees: &[
            [-1408.0, 1452.0, 4.0, 21.4],
            [-1408.5, 1458.5, 7.0, 20.1],
            [-1414.0, 1452.0, 3.0, 19.8],
            [-1415.5, 1462.5, 3.5, 19.1],
            [-1407.0, 1464.5, 5.0, 18.9],
        ],
        lot: &[
            [-1406.2, 1430.4],
            [-1423.5, 1430.5],
            [-1423.1, 1467.2],
            [-1406.0, 1467.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1638",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.45, 5.0, 7.55, 9.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.35, 5.0, 5.45, 9.6],
        }, // living
        Section {
            level: 0,
            plan: [7.55, 5.0, 12.5, 9.6],
        }, // bed
        Section {
            level: 0,
            plan: [7.6, 9.6, 12.5, 16.6],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.6, 16.6, 12.5, 18.9],
        }, // laundry
        Section {
            level: 0,
            plan: [0.35, 9.6, 5.0, 18.9],
        }, // family
        Section {
            level: 0,
            plan: [8.2, 0.6, 12.5, 5.0],
        }, // family
    ],
};
