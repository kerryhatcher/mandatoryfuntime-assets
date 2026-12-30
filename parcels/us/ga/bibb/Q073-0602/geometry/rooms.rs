//! The rooms in the four arms, each arm in a frame of its own: `u` along its end as seen from outside, and `v` in from there.
//! The nomination tells of the cross with a hall in the middle. What each room is for, and what is in it, is a guess.

use super::{SHUTTER, WHITE};
use crate::city::world::{
    home::*,
    parcels::st_joseph_church::shapes::Ink::{self, C},
};

/// What the walls are painted in the small rooms between the hall and the arms.
pub const LOBBY: Ink = C(0xd9d3c4);
const TRIM: Ink = C(0xefece2);
const STOREYS: &[[f32; 2]] = &[[0.0, 3.5], [3.85, 6.58]];
const COAT: Coat = Coat {
    wall: WHITE,
    boards: Some(0.17),
    base: WHITE,
    trim: WHITE,
    shutter: SHUTTER,
    roof: C(0xdddbd5),
    door: C(0x3f4a45),
};
/// The heights of the windows of both storeys.
const DOWN: [f32; 2] = [0.7, 2.8];
const UP: [f32; 2] = [4.35, 6.15];

const FRONT_ROOM: [f32; 4] = [-2.95, 0.0, 2.95, 6.7];
const REAR_ROOM: [f32; 4] = [-3.25, 0.0, 3.25, 5.39];
const BAY: [f32; 4] = [-1.6, -0.7, 1.6, 0.0];
const PANTRY: [f32; 4] = [3.25, 0.8, 4.6, 5.39];
const SUN: [f32; 4] = [4.6, 0.8, 6.4, 5.39];
const CORNER: [f32; 4] = [-5.6, 0.6, -3.25, 5.39];

const fn window(at: &'static [f32], half: f32, y: [f32; 2]) -> Hole {
    hole(Kind::Sash([3, 2]), at, half, y).shutters()
}
/// A door to the hall, or to the small room beside it.
const fn inner(at: &'static [f32], label: &'static str, floor: f32) -> Hole {
    hole(Kind::Inner(label), at, 0.46, [floor, floor + 2.15])
}

pub static FRONT_LEFT: Home = Home {
    at: [-941.328, 198.034, 31.0],
    floor: 41.1,
    coat: COAT,
    parts: &[Part::new(FRONT_ROOM, 8.2, 0.0, Crown::Bare)],
    walls: &[
        (
            On::Front(0.0),
            &[window(&[0.0], 0.5, UP), hole(Kind::Open, &[0.0], 1.3, [0.0, 2.9])],
        ),
        (On::Right(2.95), &[window(&[3.55], 0.5, UP), window(&[3.55], 0.5, DOWN)]),
        (
            On::Left(-2.95),
            &[window(&[2.05], 0.48, UP), window(&[1.25], 0.48, DOWN)],
        ),
        (
            On::Back(6.7),
            &[
                inner(&[1.025], "Parlor", 0.0),
                inner(&[-1.7], "Parlor", 0.0),
                inner(&[1.75], "Front bedroom", 3.85),
                inner(&[-1.7], "Front bedroom", 3.85),
            ],
        ),
    ],
    skins: &[Skin(On::Back(6.7), [-2.95, -0.4], [0.0, 6.7], 0.006, LOBBY)],
    envelope: Some(&Envelope {
        name: "raines_front_left",
        storeys: STOREYS,
        trim: TRIM,
        rooms: &[
            Section {
                level: 0,
                plan: FRONT_ROOM,
            },
            Section {
                level: 1,
                plan: FRONT_ROOM,
            },
        ],
    }),
    ..Home::EMPTY
};

pub static FRONT_RIGHT: Home = Home {
    at: [-925.822, 194.168, -59.0],
    floor: 41.1,
    coat: COAT,
    parts: &[Part::new(FRONT_ROOM, 8.2, 0.0, Crown::Bare)],
    walls: &[
        (
            On::Front(0.0),
            &[window(&[0.0], 0.5, UP), hole(Kind::Open, &[0.0], 1.3, [0.0, 2.9])],
        ),
        (On::Left(-2.95), &[window(&[3.55], 0.5, UP), window(&[3.55], 0.5, DOWN)]),
        (
            On::Right(2.95),
            &[window(&[2.05], 0.48, UP), window(&[2.05], 0.48, DOWN)],
        ),
        (
            On::Back(6.7),
            &[
                inner(&[-1.145], "Library", 0.0),
                inner(&[1.7], "Library", 0.0),
                inner(&[-1.025], "Front bedroom", 3.85),
                inner(&[1.7], "Front bedroom", 3.85),
            ],
        ),
    ],
    skins: &[Skin(On::Back(6.7), [0.4, 2.95], [0.0, 6.7], 0.006, LOBBY)],
    envelope: Some(&Envelope {
        name: "raines_front_right",
        storeys: STOREYS,
        trim: TRIM,
        rooms: &[
            Section {
                level: 0,
                plan: FRONT_ROOM,
            },
            Section {
                level: 1,
                plan: FRONT_ROOM,
            },
        ],
    }),
    ..Home::EMPTY
};

pub static REAR_LEFT: Home = Home {
    at: [-944.128, 186.51, 121.0],
    floor: 41.1,
    coat: COAT,
    parts: &[
        Part::new(REAR_ROOM, 8.2, 0.0, Crown::Bare),
        Part::new(BAY, 3.8, 0.0, Crown::Bare),
        Part::new(PANTRY, 6.1, 0.0, Crown::Bare),
        Part::new(SUN, 3.8, 0.0, Crown::Bare),
    ],
    walls: &[
        (On::Front(0.0), &[window(&[0.0], 0.5, UP)]),
        (On::Front(-0.7), &[hole(Kind::Sash([2, 2]), &[-0.42, 0.42], 0.34, DOWN)]),
        (On::Left(-3.25), &[window(&[2.42], 0.45, [4.7, 6.2])]),
        (
            On::Front(0.8),
            &[hole(Kind::Sash([2, 2]), &[5.1, 5.9], 0.3, [0.9, 3.0])],
        ),
        (
            On::Right(6.4),
            &[hole(Kind::Sash([2, 2]), &[1.4, 2.4, 3.4, 4.4], 0.34, [0.9, 3.0])],
        ),
        (
            On::Back(5.39),
            &[
                inner(&[-1.84], "Sitting room", 0.0),
                inner(&[0.45], "Sitting room", 0.0),
                inner(&[-1.84], "Back bedroom", 3.85),
                inner(&[0.45], "Back bedroom", 3.85),
            ],
        ),
    ],
    skins: &[Skin(On::Back(5.39), [-0.76, 1.75], [0.0, 6.7], 0.006, LOBBY)],
    envelope: Some(&Envelope {
        name: "raines_rear_left",
        storeys: STOREYS,
        trim: TRIM,
        rooms: &[
            Section {
                level: 0,
                plan: REAR_ROOM,
            },
            Section { level: 0, plan: BAY },
            Section { level: 0, plan: PANTRY },
            Section { level: 0, plan: SUN },
            Section {
                level: 1,
                plan: REAR_ROOM,
            },
        ],
    }),
    ..Home::EMPTY
};

pub static REAR_RIGHT: Home = Home {
    at: [-928.761, 182.678, -149.0],
    floor: 41.1,
    coat: COAT,
    parts: &[
        Part::new(REAR_ROOM, 8.2, 0.0, Crown::Bare),
        Part::new(BAY, 3.8, 0.0, Crown::Bare),
        Part::new(CORNER, 6.8, 0.0, Crown::Bare),
    ],
    walls: &[
        (On::Front(0.0), &[window(&[0.0], 0.5, UP)]),
        (On::Front(-0.7), &[hole(Kind::Sash([2, 2]), &[-0.42, 0.42], 0.34, DOWN)]),
        (On::Right(3.25), &[window(&[2.42], 0.45, [4.7, 6.2])]),
        (
            On::Left(-5.6),
            &[window(&[2.2], 0.5, DOWN), window(&[2.2], 0.5, [4.3, 5.7])],
        ),
        (
            On::Front(0.6),
            &[window(&[-4.42], 0.42, DOWN), window(&[-4.42], 0.42, [4.3, 5.7])],
        ),
        (
            On::Back(5.39),
            &[
                inner(&[2.57], "Dining room", 0.0),
                inner(&[-0.45], "Dining room", 0.0),
                inner(&[-0.45], "Back bedroom", 3.85),
            ],
        ),
    ],
    skins: &[Skin(On::Back(5.39), [-1.75, 0.76], [0.0, 6.7], 0.006, LOBBY)],
    envelope: Some(&Envelope {
        name: "raines_rear_right",
        storeys: STOREYS,
        trim: TRIM,
        rooms: &[
            Section {
                level: 0,
                plan: REAR_ROOM,
            },
            Section { level: 0, plan: BAY },
            Section { level: 0, plan: CORNER },
            Section {
                level: 1,
                plan: REAR_ROOM,
            },
            Section { level: 1, plan: CORNER },
        ],
    }),
    ..Home::EMPTY
};
