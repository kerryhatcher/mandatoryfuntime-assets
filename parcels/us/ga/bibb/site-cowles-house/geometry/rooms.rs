//! The rooms of the main house. `u` goes to the north from the middle of the front, and `v` in from it.
//!
//! Two photos of 1971 show the hall with its arch and front door, and the foot of the winding stair behind it. The nomination tells
//! of a ballroom as wide as the house. The other rooms, their doors and all furniture are a guess.

use super::{BACK, FLOOR, FRONT, GREEN, MIDDLE, STUCCO, WHITE};
use crate::city::{
    Mat,
    world::{
        home::*,
        parcels::st_joseph_church::shapes::Ink::{self, C},
    },
};

const PALE: Ink = C(0xe4dfd0);
const TRIM: Ink = C(0xf1eee4);
/// The upper floor, over the lower one.
pub const RISE: f32 = 4.52;
pub const STOREYS: &[[f32; 2]] = &[[0.0, 4.0], [RISE, 8.5]];
/// The wall between the front rooms and the stair, and the sides of the stair's room.
pub const ARCH: f32 = 7.05;
pub const LEFT: f32 = -2.85;
pub const RIGHT: f32 = 2.45;
/// Half the width of the hall, as the door in it shows.
const HALL: f32 = 1.8;
const DEEP: f32 = FRONT - BACK;
const TOP: f32 = 9.0;
/// Half the arch, and the opening over it.
pub const WAY: f32 = 1.1;
pub const WAY_UP: f32 = 0.9;
pub const HEAD: [f32; 2] = [3.86, 7.6];
/// Where the doors from the stair to the room at its right are.
pub const SIDE_DOOR: f32 = 8.72;
const DOWN: [f32; 2] = [0.75, 3.1];
const UP: [f32; 2] = [5.15, 7.25];

const fn window(at: &'static [f32], half: f32, y: [f32; 2]) -> Hole {
    hole(Kind::Sash([3, 2]), at, half, y).shutters()
}

pub static HOME: Home = Home {
    at: [FRONT, MIDDLE, 270.0],
    floor: FLOOR,
    coat: Coat {
        wall: STUCCO,
        boards: None,
        base: STUCCO,
        trim: WHITE,
        shutter: GREEN,
        roof: C(0x9a4b41),
        door: Ink::M(Mat::Bark),
    },
    parts: &[
        Part::new([-8.0, 0.0, 8.0, ARCH], TOP, 0.0, Crown::Bare),
        Part::new([RIGHT, ARCH, 8.0, DEEP], TOP, 0.0, Crown::Bare),
        Part::new([-8.0, ARCH, LEFT, DEEP], TOP, 0.0, Crown::Bare),
    ],
    // The windows of the sides stand clear of the chimneys.
    walls: &[
        (
            On::Front(0.0),
            &[
                window(&[-6.4, -3.6, 3.6, 6.4], 0.6, DOWN),
                window(&[-6.4, -3.6, 3.6, 6.4], 0.6, UP),
                hole(Kind::Door, &[0.0], 0.6, [0.0, 2.5]),
                hole(Kind::Glazed, &[0.0], 0.48, [RISE, 6.75]),
            ],
        ),
        (
            On::Right(8.0),
            &[window(&[4.9, 10.9], 0.55, DOWN), window(&[4.9, 10.9], 0.55, UP)],
        ),
        (
            On::Left(-8.0),
            &[window(&[4.9, 10.9], 0.55, DOWN), window(&[4.9, 10.9], 0.55, UP)],
        ),
        (On::Back(DEEP), &[window(&[-6.1, -3.75, 3.6, 6.1], 0.5, [5.4, 7.3])]),
        (
            On::Back(ARCH),
            &[
                hole(Kind::Open, &[0.0], WAY, [0.0, HEAD[0]]),
                hole(Kind::Open, &[0.0], WAY_UP, [RISE, HEAD[1]]),
            ],
        ),
        (
            On::Left(RIGHT),
            &[
                hole(Kind::Inner("Library"), &[SIDE_DOOR], 0.48, [0.0, 2.2]),
                hole(Kind::Inner("Bedroom"), &[SIDE_DOOR], 0.48, [RISE, RISE + 2.2]),
            ],
        ),
    ],
    // The walls towards the stair are plastered.
    skins: &[
        Skin(On::Back(ARCH), [LEFT, RIGHT], [-0.1, TOP], 0.006, PALE),
        Skin(On::Right(LEFT), [ARCH + 0.003, 12.35], [-0.1, TOP], 0.006, PALE),
        Skin(On::Left(RIGHT), [ARCH + 0.003, 12.35], [-0.1, TOP], 0.006, PALE),
    ],
    envelope: Some(&Envelope {
        name: "cowles",
        storeys: STOREYS,
        trim: TRIM,
        rooms: &[
            Section {
                level: 0,
                plan: [-HALL, 0.0, HALL, ARCH],
            },
            Section {
                level: 0,
                plan: [HALL, 0.0, 8.0, ARCH],
            },
            Section {
                level: 0,
                plan: [-8.0, 0.0, -HALL, ARCH],
            },
            Section {
                level: 0,
                plan: [RIGHT, ARCH, 8.0, DEEP],
            },
            Section {
                level: 0,
                plan: [-8.0, ARCH, LEFT, DEEP],
            },
            Section {
                level: 1,
                plan: [-8.0, 0.0, 8.0, ARCH],
            },
            Section {
                level: 1,
                plan: [RIGHT, ARCH, 8.0, DEEP],
            },
            Section {
                level: 1,
                plan: [-8.0, ARCH, LEFT, DEEP],
            },
        ],
    }),
    ..Home::EMPTY
};
