//! The walls with their windows, and the rooms. A sketch of the first floor of 2026 gives its rooms and photos show the hall
//! upstairs and one room with a mantel. The rest of the upper floor is a guess.

use super::{DOOR, FLOOR, HOUSE, PAINT, REAR, WHITE};
use crate::city::world::{home::*, parcels::st_joseph_church::shapes::Ink::C};

const LEFT: f32 = -2.3;
const RIGHT: f32 = 2.2;
/// Between the front rooms and those behind them.
const HALF: f32 = 8.55;

pub static HOME: Home = Home {
    at: [-1016.6, 273.8, -16.15],
    floor: FLOOR,
    coat: Coat {
        wall: WHITE,
        boards: Some(0.17),
        base: C(0xdedbd2),
        trim: PAINT.trim,
        shutter: PAINT.shutter,
        roof: C(0x75777b),
        door: C(0x5b3a28),
    },
    parts: &[
        Part::new(HOUSE, 8.4, 0.0, Crown::Bare),
        Part::new(REAR, 8.15, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(HOUSE[1]),
            &[
                hole(Kind::Entrance, &[DOOR], 0.5, [0.0, 2.25]),
                hole(Kind::Fixed([2, 4]), &[DOOR], 0.58, [3.88, 6.2]),
                sash(&[-6.2, -3.0, 3.6, 6.2], 0.5, [0.6, 2.9]).panes([3, 4]).shutters(),
                sash(&[-6.2, -3.0, 3.6, 6.2], 0.5, [4.2, 6.15]).panes([3, 4]).shutters(),
            ],
        ),
        (
            On::Left(HOUSE[0]),
            &[
                sash(&[4.7, 7.3, 9.9, 12.5], 0.5, [0.6, 2.9]).panes([3, 4]).shutters(),
                sash(&[4.7, 7.3, 9.9, 12.5], 0.5, [4.2, 6.15]).panes([3, 4]).shutters(),
            ],
        ),
        (
            On::Right(HOUSE[2]),
            &[
                sash(&[4.7, 7.3, 9.9, 12.5], 0.5, [0.6, 2.9]).panes([3, 4]).shutters(),
                sash(&[4.7, 7.3, 9.9, 12.5], 0.5, [4.2, 6.15]).panes([3, 4]).shutters(),
                sash(&[15.8], 0.42, [0.9, 2.9]).panes([3, 4]),
                sash(&[15.8], 0.42, [4.45, 6.15]).panes([3, 4]),
            ],
        ),
        (
            On::Back(REAR[3]),
            &[
                sash(&[6.2, -0.4], 0.5, [4.75, 6.55]).panes([3, 4]),
                sash(&[-3.7], 0.5, [4.75, 6.55]).panes([3, 4]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "randolph_whittle_house",
    storeys: &[[0.0, 3.35], [3.8, 6.95]],
    trim: C(0xeeece4),
    rooms: &[
        Section {
            level: 0,
            plan: [LEFT, HOUSE[1], RIGHT, HOUSE[3]],
        },
        Section {
            level: 0,
            plan: [HOUSE[0], HOUSE[1], LEFT, HALF],
        },
        Section {
            level: 0,
            plan: [HOUSE[0], HALF, LEFT, HOUSE[3]],
        },
        Section {
            level: 0,
            plan: [RIGHT, HOUSE[1], HOUSE[2], HALF],
        },
        Section {
            level: 0,
            plan: [RIGHT, HALF, HOUSE[2], 13.1],
        },
        Section {
            level: 0,
            plan: [RIGHT, 13.1, HOUSE[2], HOUSE[3]],
        },
        Section { level: 0, plan: REAR },
        Section {
            level: 1,
            plan: [LEFT, HOUSE[1], RIGHT, REAR[3]],
        },
        Section {
            level: 1,
            plan: [HOUSE[0], HOUSE[1], LEFT, HALF],
        },
        Section {
            level: 1,
            plan: [HOUSE[0], HALF, LEFT, HOUSE[3]],
        },
        Section {
            level: 1,
            plan: [RIGHT, HOUSE[1], HOUSE[2], HALF],
        },
        Section {
            level: 1,
            plan: [RIGHT, HALF, HOUSE[2], HOUSE[3]],
        },
        Section {
            level: 1,
            plan: [RIGHT, REAR[1], REAR[2], REAR[3]],
        },
        Section {
            level: 1,
            plan: [REAR[0], REAR[1], LEFT, REAR[3]],
        },
    ],
};
