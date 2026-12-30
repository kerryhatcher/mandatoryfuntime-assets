//! The rooms of the Center for Strings. Mercer tells of a hall with 60 seats downstairs, and of rooms to teach and to practise in
//! upstairs. Where they are is a guess, but for what the windows and the outline allow.

use super::{BACK, DOOR, FLOOR, HOUSE, PAINT, REAR, REAR_EAVES, ROOM, STAIR, STUCCO};
use crate::city::world::{home::*, parcels::st_joseph_church::shapes::Ink::C};

/// The hall from the front door to the back, and the walls between the rooms behind.
const HALL: [f32; 2] = [-1.2, 2.2];
const LEFT: f32 = -6.6;
const LOBBY: [f32; 2] = [23.2, 25.2];
/// The upper floor.
const UP: f32 = 4.05;

/// A tall sash window with two panes across, under a small cornice.
const fn tall(at: &'static [f32], half: f32, y: [f32; 2]) -> Hole {
    hole(Kind::Sash([2, 1]), at, half, y).head(Head::Cornice)
}

pub static HOME: Home = Home {
    at: [-1049.0, 61.8, -105.0],
    floor: FLOOR,
    coat: Coat {
        wall: STUCCO,
        boards: None,
        base: STUCCO,
        trim: PAINT.trim,
        shutter: PAINT.shutter,
        roof: C(0x5f6063),
        door: C(0x4a3323),
    },
    parts: &[
        Part::new(REAR, REAR_EAVES - 0.12 - FLOOR, 0.0, Crown::Bare),
        Part::new(BACK, REAR_EAVES - FLOOR, 0.0, Crown::Bare),
        Part::new(STAIR, 8.7, 0.0, Crown::Bare),
        Part::new(ROOM, 8.9, 0.0, Crown::Bare),
        Part::new(HOUSE, 8.9, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(HOUSE[1]),
            &[
                hole(Kind::Entrance, &[DOOR], 0.5, [0.0, 2.55]),
                tall(&[-6.0, -3.2], 0.42, [4.6, 6.9]),
                tall(&[-6.0, -3.2], 0.48, [0.25, 3.5]),
                hole(Kind::Arched(2), &[0.4], 0.58, [4.6, 6.4]),
            ],
        ),
        (
            On::Right(HOUSE[2]),
            &[
                tall(&[6.0, 9.0, 12.0, 15.2, 18.2], 0.46, [4.6, 6.9]),
                tall(&[6.0, 9.0, 12.0, 15.2, 18.2], 0.5, [0.25, 3.5]),
            ],
        ),
        (
            On::Left(HOUSE[0]),
            &[
                tall(&[6.0, 9.0, 12.0], 0.46, [4.6, 6.9]),
                tall(&[6.0, 9.0, 12.0], 0.5, [0.25, 3.5]),
            ],
        ),
        (
            On::Left(ROOM[0]),
            &[
                tall(&[15.8, 18.4], 0.46, [4.6, 6.9]),
                tall(&[15.8, 18.4], 0.46, [0.7, 3.2]),
            ],
        ),
        (
            On::Left(REAR[0]),
            &[
                tall(&[21.5, 23.1, 24.8, 26.4], 0.36, [4.9, 6.8]),
                tall(&[22.0, 25.4, 27.2], 0.45, [0.4, 2.5]),
            ],
        ),
        (
            On::Right(REAR[2]),
            &[
                tall(&[22.2, 24.6, 27.0], 0.42, [4.9, 6.8]),
                tall(&[22.2, 24.6, 27.0], 0.45, [0.4, 2.5]),
            ],
        ),
        (On::Back(REAR[3]), &[tall(&[-9.5], 0.42, [4.9, 6.8])]),
        (
            On::Back(BACK[3]),
            &[
                tall(&[0.8, 2.4, 4.0, 5.6], 0.5, [5.1, 7.1]),
                tall(&[0.8, 2.4, 4.0, 5.6], 0.5, [0.6, 2.7]),
            ],
        ),
        (
            On::Back(STAIR[3]),
            &[tall(&[-2.7], 0.5, [0.6, 2.4]), tall(&[-2.7], 0.5, [5.0, 6.8])],
        ),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_315",
    storeys: &[[0.0, 3.75], [UP, 7.4]],
    trim: C(0xf3f0e8),
    rooms: &[
        Section {
            level: 0,
            plan: [HALL[0], HOUSE[1], HALL[1], HOUSE[3]],
        },
        // The hall with 60 seats has the side without windows in front, where the players sit.
        Section {
            level: 0,
            plan: [HALL[1], HOUSE[1], HOUSE[2], HOUSE[3]],
        },
        Section {
            level: 0,
            plan: [HOUSE[0], HOUSE[1], HALL[0], 11.2],
        },
        Section {
            level: 0,
            plan: [HOUSE[0], 11.2, HALL[0], HOUSE[3]],
        },
        Section { level: 0, plan: ROOM },
        Section {
            level: 0,
            plan: [HALL[0], REAR[1], 1.6, REAR[3]],
        },
        Section {
            level: 0,
            plan: [1.6, REAR[1], REAR[2], REAR[3]],
        },
        Section {
            level: 0,
            plan: [LEFT, LOBBY[0], HALL[0], LOBBY[1]],
        },
        Section {
            level: 0,
            plan: [LEFT, REAR[1], HALL[0], LOBBY[0]],
        },
        Section {
            level: 0,
            plan: [LEFT, LOBBY[1], -3.9, REAR[3]],
        },
        Section {
            level: 0,
            plan: [-3.9, LOBBY[1], HALL[0], REAR[3]],
        },
        Section {
            level: 0,
            plan: [REAR[0], REAR[1], LEFT, 24.2],
        },
        Section {
            level: 0,
            plan: [REAR[0], 24.2, LEFT, REAR[3]],
        },
        Section { level: 0, plan: BACK },
        Section { level: 0, plan: STAIR },
        Section {
            level: 1,
            plan: [HALL[0], HOUSE[1], HALL[1], HOUSE[3]],
        },
        Section {
            level: 1,
            plan: [HALL[1], 3.8, HOUSE[2], 7.5],
        },
        Section {
            level: 1,
            plan: [HALL[1], 7.5, HOUSE[2], 10.5],
        },
        Section {
            level: 1,
            plan: [HALL[1], 10.5, HOUSE[2], 13.6],
        },
        Section {
            level: 1,
            plan: [HALL[1], 13.6, HOUSE[2], 16.7],
        },
        Section {
            level: 1,
            plan: [HALL[1], 16.7, HOUSE[2], 20.3],
        },
        Section {
            level: 1,
            plan: [HOUSE[0], HOUSE[1], HALL[0], 11.2],
        },
        Section {
            level: 1,
            plan: [HOUSE[0], 11.2, HALL[0], HOUSE[3]],
        },
        Section { level: 1, plan: ROOM },
        Section {
            level: 1,
            plan: [HALL[0], REAR[1], 1.6, REAR[3]],
        },
        Section {
            level: 1,
            plan: [1.6, REAR[1], REAR[2], REAR[3]],
        },
        Section {
            level: 1,
            plan: [LEFT, LOBBY[0], HALL[0], LOBBY[1]],
        },
        Section {
            level: 1,
            plan: [LEFT, REAR[1], HALL[0], LOBBY[0]],
        },
        Section {
            level: 1,
            plan: [LEFT, LOBBY[1], HALL[0], REAR[3]],
        },
        Section {
            level: 1,
            plan: [REAR[0], REAR[1], LEFT, 24.2],
        },
        Section {
            level: 1,
            plan: [REAR[0], 24.2, LEFT, REAR[3]],
        },
        Section { level: 1, plan: BACK },
        Section { level: 1, plan: STAIR },
    ],
};
