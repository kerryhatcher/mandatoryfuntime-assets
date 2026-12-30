//! The rooms: a "half house", with two parlours beside the stair hall and one room across the back. The nomination says so, and
//! photos show the stair, a parlour, the dining room and the brick kitchen. The rest of the upper floors is a guess.

use super::{BOARDS, BRICK, FLOOR, WHITE};
use crate::city::world::{home::*, parcels::st_joseph_church::shapes::Ink::C};

/// The floor of the kitchen behind, which lies on the ground.
pub const KITCHEN: f32 = 13.27;
const DOOR: f32 = 2.8;
/// The wall between the hall and the parlours, and the one between those.
const HALL: f32 = 1.25;
const PARLOURS: f32 = 10.65;
const MAIN: [f32; 4] = [-4.5, 5.5, 4.6, 15.8];
const BACK: [f32; 4] = [-3.1, 15.8, 3.7, 21.4];

const TRIM: u32 = 0xf2efe6;

const PANES: Kind = Kind::Fixed([3, 4]);

/// Its own `u` goes west and `v` south, both from (-428.5, 0).
pub static HOUSE: Home = Home {
    at: [-428.5, 0.0, 180.0],
    floor: FLOOR,
    coat: Coat {
        wall: BOARDS,
        boards: None,
        base: BRICK,
        trim: WHITE,
        shutter: C(0x1b1d1f),
        roof: C(0x55585d),
        door: C(0x23302b),
    },
    parts: &[
        Part::new(MAIN, 6.0, 0.0, Crown::Bare),
        Part::new(BACK, 6.9, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(5.5),
            &[
                hole(Kind::Entrance, &[DOOR], 0.5, [0.0, 2.1]),
                hole(PANES, &[0.05, -2.7], 0.5, [0.3, 2.6]),
                hole(PANES, &[DOOR, -2.7], 0.5, [3.35, 5.2]),
                hole(PANES, &[0.05], 0.52, [2.98, 5.2]),
            ],
        ),
        (
            On::Left(-4.5),
            &[
                hole(PANES, &[8.4, 12.6], 0.45, [0.3, 2.4]),
                hole(PANES, &[8.4, 12.6], 0.45, [3.35, 5.1]),
            ],
        ),
        (On::Right(4.6), &[hole(PANES, &[8.4, 12.6], 0.45, [3.35, 5.1])]),
        (On::Left(-3.1), &[hole(PANES, &[17.2, 20.0], 0.42, [4.2, 5.8])]),
        (
            On::Right(3.7),
            &[
                hole(PANES, &[17.2, 20.0], 0.42, [0.5, 2.4]),
                hole(PANES, &[17.2, 20.0], 0.42, [4.2, 5.8]),
            ],
        ),
        (On::Back(21.4), &[hole(PANES, &[-1.6, 2.2], 0.45, [4.2, 5.8])]),
    ],
    envelope: Some(&ROOMS),
    ..Home::EMPTY
};

static ROOMS: Envelope = Envelope {
    name: "mulberry_st_856",
    storeys: &[[0.0, 2.72], [2.95, 5.9]],
    trim: C(TRIM),
    rooms: &[
        Section {
            level: 0,
            plan: [HALL, 5.5, 4.6, 15.8],
        },
        Section {
            level: 0,
            plan: [-4.5, 5.5, HALL, PARLOURS],
        },
        Section {
            level: 0,
            plan: [-4.5, PARLOURS, HALL, 15.8],
        },
        Section { level: 0, plan: BACK },
        Section {
            level: 1,
            plan: [HALL, 5.5, 4.6, 15.8],
        },
        Section {
            level: 1,
            plan: [-4.5, 5.5, HALL, PARLOURS],
        },
        Section {
            level: 1,
            plan: [-4.5, PARLOURS, HALL, 15.8],
        },
        Section { level: 1, plan: BACK },
    ],
};

/// The kitchen with rooms over it. Its own `u` goes east and `v` north, both from the middle of its door side.
pub static QUARTERS: Home = Home {
    at: [-420.55, 34.3, 0.0],
    floor: KITCHEN,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: WHITE,
        shutter: C(0x1b1d1f),
        roof: C(0x55585d),
        door: C(0x1b1d1f),
    },
    parts: &[Part::new([-5.05, 0.0, 5.05, 5.3], 5.9, 0.0, Crown::Bare)],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Door, &[0.0], 0.46, [0.0, 2.05]),
                hole(PANES, &[-3.2, 3.2], 0.42, [1.0, 2.6]),
                hole(PANES, &[-3.2, 3.2], 0.42, [3.9, 5.4]),
            ],
        ),
        (
            On::Back(5.3),
            &[
                hole(PANES, &[-3.2, 3.2], 0.42, [1.0, 2.6]),
                hole(PANES, &[-3.2, 3.2], 0.42, [3.9, 5.4]),
            ],
        ),
        (On::Left(-5.05), &[hole(PANES, &[2.65], 0.42, [3.9, 5.4])]),
        (On::Right(5.05), &[hole(PANES, &[2.65], 0.42, [3.9, 5.4])]),
    ],
    envelope: Some(&QUARTERS_ROOMS),
    ..Home::EMPTY
};

static QUARTERS_ROOMS: Envelope = Envelope {
    name: "mulberry_st_856_kitchen",
    storeys: &[[0.0, 2.9], [3.15, 5.75]],
    trim: C(0x7a3a30),
    rooms: &[
        Section {
            level: 0,
            plan: [-5.05, 0.0, 1.0, 5.3],
        },
        Section {
            level: 0,
            plan: [1.0, 0.0, 5.05, 5.3],
        },
        Section {
            level: 1,
            plan: [-5.05, 0.0, 1.0, 5.3],
        },
        Section {
            level: 1,
            plan: [1.0, 0.0, 5.05, 5.3],
        },
    ],
};
