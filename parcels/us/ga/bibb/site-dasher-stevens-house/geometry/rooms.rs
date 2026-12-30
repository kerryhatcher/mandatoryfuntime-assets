//! The walls with their openings, and the rooms. A plan of about 1904, drawn before the house was changed, gives the hall, the
//! parlour, the sitting and dining rooms, the bedroom and the rooms at the back, and how they join. It was fitted to the
//! outline that the survey shows. The upper floor is a guess.

use super::{BACK, BRICK, EAST, FLOOR, FRONT, HALF, MIDDLE, REAR, TURN, WEST, WHITE};
use crate::city::{
    Mat,
    world::{home::*, parcels::st_joseph_church::shapes::Ink::C},
};

/// The side walls of the narrow front of the house.
const LEFT: f32 = MIDDLE - HALF;
const RIGHT: f32 = MIDDLE + HALF;
/// The hall at the front, and where it is wider for the stair.
const HALL: [f32; 2] = [-0.9, 1.4];
const STAIR: f32 = -2.1;
/// The walls across, behind the bedroom and in the low part.
const CROSS: f32 = 15.4;
const PANTRY: f32 = 20.3;
const BATHS: f32 = 21.0;

pub static HOME: Home = Home {
    at: [-517.0, 976.0, 204.0],
    floor: FLOOR,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: WHITE,
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0xf0eee6),
    },
    parts: &[
        Part::new([LEFT, FRONT, RIGHT, TURN], 7.25, 0.0, Crown::Bare),
        Part::new([EAST, TURN, WEST, BACK], 7.25, 0.0, Crown::Bare),
        Part::new(REAR, 3.6, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(FRONT),
            &[
                hole(Kind::Shop, &[MIDDLE], 0.68, [0.0, 2.25]),
                sash(
                    &[MIDDLE - 4.65, MIDDLE - 2.45, MIDDLE + 2.45, MIDDLE + 4.65],
                    0.42,
                    [0.05, 2.2],
                ),
                sash(
                    &[MIDDLE - 4.65, MIDDLE - 2.45, MIDDLE + 2.45, MIDDLE + 4.65],
                    0.38,
                    [4.05, 5.7],
                ),
                hole(Kind::Fixed([3, 4]), &[MIDDLE], 0.42, [3.95, 5.92]),
            ],
        ),
        (On::Front(TURN), &[sash(&[-7.0], 0.35, [4.05, 5.7])]),
        (
            On::Left(LEFT),
            &[sash(&[7.9], 0.45, [0.05, 2.75]), sash(&[7.9], 0.45, [4.05, 5.7])],
        ),
        (
            On::Left(EAST),
            &[
                sash(&[11.9, 16.3], 0.45, [0.05, 2.75]),
                sash(&[11.9, 16.3], 0.45, [4.05, 5.7]),
            ],
        ),
        (On::Right(RIGHT), &[sash(&[7.9], 0.45, [4.05, 5.7])]),
        (
            On::Right(WEST),
            &[
                sash(&[14.2, 16.6], 0.45, [0.9, 2.7]),
                sash(&[14.2, 16.6], 0.45, [4.05, 5.7]),
            ],
        ),
        (On::Back(BACK), &[sash(&[0.0, 4.0], 0.42, [4.8, 6.3])]),
        (On::Left(REAR[0]), &[sash(&[19.2, 23.0], 0.48, [0.8, 2.7])]),
        (On::Right(REAR[2]), &[sash(&[19.2, 23.0], 0.48, [0.8, 2.7])]),
        (
            On::Back(REAR[3]),
            &[
                hole(Kind::Door, &[1.2], 0.45, [0.0, 2.1]),
                sash(&[-5.4, -3.0, 5.2], 0.48, [0.8, 2.7]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [0.4, REAR[3], 2.0, REAR[3] + 1.2],
        y: [-0.06, 3.0],
        roof: Crown::Bare,
        posts: &[],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "dasher_stevens_house",
    storeys: &[[0.0, 3.4], [3.85, 6.9]],
    trim: C(0x6a3826),
    rooms: &[
        Section {
            level: 0,
            plan: [HALL[0], FRONT, HALL[1], TURN],
        },
        Section {
            level: 0,
            plan: [STAIR, TURN, HALL[1], BACK],
        },
        Section {
            level: 0,
            plan: [LEFT, FRONT, HALL[0], TURN],
        },
        Section {
            level: 0,
            plan: [HALL[1], FRONT, RIGHT, TURN],
        },
        Section {
            level: 0,
            plan: [HALL[1], TURN, WEST, CROSS],
        },
        Section {
            level: 0,
            plan: [HALL[1], CROSS, WEST, BACK],
        },
        Section {
            level: 0,
            plan: [EAST, TURN, STAIR, CROSS],
        },
        Section {
            level: 0,
            plan: [EAST, CROSS, STAIR, BACK],
        },
        Section {
            level: 0,
            plan: [REAR[0], BACK, -2.0, PANTRY],
        },
        Section {
            level: 0,
            plan: [REAR[0], PANTRY, -2.0, REAR[3]],
        },
        Section {
            level: 0,
            plan: [-2.0, BACK, -0.2, BATHS],
        },
        Section {
            level: 0,
            plan: [-2.0, BATHS, -0.2, REAR[3]],
        },
        Section {
            level: 0,
            plan: [-0.2, BACK, 2.6, REAR[3]],
        },
        Section {
            level: 0,
            plan: [2.6, BACK, REAR[2], PANTRY],
        },
        Section {
            level: 0,
            plan: [2.6, PANTRY, REAR[2], REAR[3]],
        },
        Section {
            level: 1,
            plan: [STAIR, FRONT, HALL[1], BACK],
        },
        Section {
            level: 1,
            plan: [LEFT, FRONT, STAIR, TURN],
        },
        Section {
            level: 1,
            plan: [HALL[1], FRONT, RIGHT, TURN],
        },
        Section {
            level: 1,
            plan: [EAST, TURN, STAIR, CROSS],
        },
        Section {
            level: 1,
            plan: [EAST, CROSS, STAIR, BACK],
        },
        Section {
            level: 1,
            plan: [HALL[1], TURN, WEST, CROSS],
        },
        Section {
            level: 1,
            plan: [HALL[1], CROSS, WEST, BACK],
        },
    ],
};
