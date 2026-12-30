//! 1389 Jefferson Street: the Bobby Jones Performing Arts Center: a small house of red brick over a high basement, with a steep hipped roof and a gabled wing for the entry. It is overgrown and shut.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0068"],
    address: "1389 Jefferson St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Outside walls, doors, windows and rooms",
            known: Known::Measured,
            from: "Design drawings of April 2023 in a county packet, marked not for reproduction: sizes only",
        },
        Evidence {
            what: "Red brick, grey foot, dark roof, boards in the windows, white trim, creeper",
            known: Known::Seen,
            from: "Photo of 2021, looked at only",
        },
        Evidence {
            what: "Roof, light and dark slopes, chimney, stair from the street, rough grass",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms are shown as they were planned; they had not been built by 2025",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms and their doors",
            known: Known::Seen,
            from: "Design drawings of April 2023 in a county packet, marked not for reproduction: sizes only",
        },
        Evidence {
            what: "The furniture, and the rooms as planned in 2023; the basement with two homes is shut and the steps in the entry are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1270.1, 328.7));

pub static HOME: Home = Home {
    at: [-1280.00, 326.03, 74.6],
    floor: 23.64,
    coat: Coat {
        wall: C(0x94452f),
        boards: None,
        base: C(0x9b9a92),
        trim: C(0xefece4),
        shutter: C(0x2a302e),
        roof: C(0x4e5257),
        door: C(0xe9e6de),
    },
    parts: &[
        Part::new(
            [0.0, 2.9, 10.6, 16.3],
            3.8,
            0.35,
            Crown::Deck([4.0, 8.0, 6.6, 11.2], 7.6),
        ),
        Part::new([6.6, 0.0, 12.1, 2.9], 3.35, 0.35, Crown::Deep(5.4)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[10.6], 0.48, [0.0, 2.15]),
                sash(&[9.35], 0.36, [3.7, 4.48]).panes([2, 2]),
            ],
        ),
        (
            On::Back(2.9),
            &[
                sash(&[11.35], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[9.35], 0.36, [3.7, 4.48]).panes([2, 2]),
            ],
        ),
        (
            On::Front(2.9),
            &[sash(&[4.2, 5.3, 6.4], 0.45, [0.9, 2.4]).panes([2, 2])],
        ),
        (On::Front(0.0), &[sash(&[7.9], 0.42, [0.9, 2.2]).panes([2, 2])]),
        (
            On::Left(0.0),
            &[sash(&[4.9, 5.9, 9.5, 10.5, 13.6, 14.6], 0.42, [0.9, 2.4]).panes([2, 2])],
        ),
        (On::Right(10.6), &[hole(Kind::Glazed, &[13.9], 0.46, [0.0, 2.1])]),
    ],
    porches: &[Porch {
        deck: [9.8, -1.1, 11.4, 0.0],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([10.6, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    stacks: &[Stack {
        at: [-0.35, 8.6],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[10.6, -1.5], [10.6, -8.65]], 1.4)],
        shrubs: &[
            ([0.8, 1.8], 0.9, 1.6, Mat::DarkLeaf),
            ([2.4, 1.8], 0.8, 1.2, Mat::DarkLeaf),
            ([-0.9, 5.0], 0.9, 1.5, Mat::DarkLeaf),
        ],
        trees: &[
            [-1257.0, 322.0, 7.0, 13.8],
            [-1258.0, 315.5, 7.0, 12.7],
            [-1266.0, 320.0, 2.5, 10.3],
            [-1279.0, 324.5, 2.0, 4.1],
            [-1274.0, 320.5, 1.5, 5.0],
        ],
        lot: &[
            [-1257.0, 314.2],
            [-1283.8, 323.0],
            [-1277.0, 348.5],
            [-1250.4, 338.8],
            [-1251.1, 334.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "jefferson_st_1389",
    storeys: &[[0.0, 3.2]],
    trim: C(0xefece4),
    rooms: &[
        Section {
            level: 0,
            plan: [6.6, 0.0, 12.1, 2.9],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.9, 10.6, 12.9],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 12.9, 5.3, 16.3],
        }, // hall
        Section {
            level: 0,
            plan: [5.3, 12.9, 7.8, 16.3],
        }, // half
        Section {
            level: 0,
            plan: [7.8, 12.9, 10.6, 16.3],
        }, // hall
    ],
};
