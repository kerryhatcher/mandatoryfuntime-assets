//! The insides, as they were in January 2006, when the hall was a restaurant with a dance floor: photos and a plan that is not to
//! scale show them. The pool room and the dance floor are open to the steel trusses of the roof, with a loft round them.

use super::{BRICK, FRONT, MIDDLE, PAINT, REAR, SITE, TOP, WHITE};
use crate::city::{
    Scene,
    world::{
        home::*,
        parcels::st_joseph_church::shapes::{
            Ink::{self, C},
            bar,
        },
    },
};

/// The heights of the main floor, as in the front door.
pub const FLOOR: f32 = 2.95;
const LEFT: f32 = FRONT[0];
const NEAR: f32 = FRONT[1];
const RIGHT: f32 = FRONT[2];
const STEP: f32 = FRONT[3];
const NOOK: f32 = MIDDLE[0];
const TURN: f32 = MIDDLE[3];
const LONG: f32 = REAR[0];
const FAR: f32 = REAR[3];
/// The wall between the pool room and the small rooms, and the passage behind those.
const SPINE: f32 = 1.97;
const PASSAGE: f32 = 6.96;

pub static HOME: Home = Home {
    at: [-679.0, -464.0, -90.5],
    floor: FLOOR,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: WHITE,
        shutter: PAINT.shutter,
        roof: C(0xdedcd4),
        door: C(0x5b4636),
    },
    parts: &[
        Part::new(FRONT, TOP - FLOOR, 0.0, Crown::Bare),
        Part::new(MIDDLE, TOP - FLOOR, 0.0, Crown::Bare),
        Part::new(REAR, TOP - FLOOR, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(NEAR),
            &[
                hole(Kind::Door, &[0.4], 0.46, [0.0, 2.1]),
                hole(Kind::Fixed([4, 6]), &[-5.95, 6.72], 0.72, [1.0, 3.65]),
                hole(Kind::Fixed([2, 6]), &[-2.78, 3.55], 0.38, [1.0, 3.65]),
                hole(Kind::Fixed([4, 3]), &[-5.95, 0.4, 6.72], 0.72, [5.1, 6.5]),
                hole(Kind::Fixed([2, 3]), &[-2.78, 3.55], 0.38, [5.1, 6.5]),
            ],
        ),
        (
            On::Right(RIGHT),
            &[
                hole(
                    Kind::Fixed([4, 4]),
                    &[3.8, 7.55, 11.3, 15.1, 19.0, 23.6, 28.3, 33.2],
                    0.68,
                    [1.1, 3.6],
                ),
                hole(
                    Kind::Fixed([4, 3]),
                    &[3.8, 7.55, 11.3, 15.1, 19.0, 23.6, 28.3, 33.2],
                    0.68,
                    [5.3, 6.6],
                ),
                hole(Kind::Fixed([4, 3]), &[19.0, 28.3], 0.68, [-3.05, -1.9]),
                hole(Kind::Shop, &[23.6], 0.7, [-4.15, -1.65]),
            ],
        ),
        (On::Left(NOOK), &[hole(Kind::Fixed([4, 3]), &[18.0], 0.68, [5.3, 6.6])]),
        (
            On::Back(FAR),
            &[hole(Kind::Fixed([4, 3]), &[-0.3, 3.25, 6.85], 0.68, [5.15, 6.55])],
        ),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "macon_railway_substation",
    storeys: &[[-4.15, -0.35], [0.0, 3.7], [3.95, 8.0]],
    trim: C(0x3a2a22),
    rooms: &[
        // The basement: the dining room and the snack bar are in photos, the rest is a guess.
        Section {
            level: 0,
            plan: [1.0, NEAR, RIGHT, STEP],
        },
        Section {
            level: 0,
            plan: [LEFT, NEAR, 1.0, STEP],
        },
        Section {
            level: 0,
            plan: [NOOK, STEP, RIGHT, TURN],
        },
        Section {
            level: 0,
            plan: [1.0, TURN, RIGHT, 30.0],
        },
        Section {
            level: 0,
            plan: [LONG, TURN, 1.0, 30.0],
        },
        Section {
            level: 0,
            plan: [LONG, 30.0, RIGHT, FAR],
        },
        // The main floor.
        Section {
            level: 1,
            plan: [LEFT, NEAR, -1.45, 6.3],
        },
        Section {
            level: 1,
            plan: [-1.45, NEAR, SPINE, 6.3],
        },
        Section {
            level: 1,
            plan: [LEFT, 6.3, SPINE, STEP],
        },
        Section {
            level: 1,
            plan: [SPINE, NEAR, RIGHT, 6.3],
        },
        Section {
            level: 1,
            plan: [SPINE, 6.3, 5.2, 10.2],
        },
        Section {
            level: 1,
            plan: [5.2, 6.3, PASSAGE, 10.2],
        },
        Section {
            level: 1,
            plan: [SPINE, 10.2, PASSAGE, 12.7],
        },
        Section {
            level: 1,
            plan: [SPINE, 12.7, PASSAGE, STEP],
        },
        Section {
            level: 1,
            plan: [PASSAGE, 6.3, RIGHT, STEP],
        },
        Section {
            level: 1,
            plan: [NOOK, STEP, RIGHT, TURN],
        },
        Section {
            level: 1,
            plan: [LONG, TURN, RIGHT, FAR],
        },
        // The loft.
        Section { level: 2, plan: FRONT },
        Section { level: 2, plan: MIDDLE },
        Section { level: 2, plan: REAR },
    ],
};

/// The steel trusses under the roof, each with a flat foot, a post in the middle and slanting bars.
pub fn trusses(s: &mut Scene) {
    const STEEL: Ink = C(0x2b2624);
    let [low, high] = [FLOOR + 6.85, FLOOR + 7.9];
    let middle = |a: f32, b: f32| (a + b) / 2.0;
    for (from, v) in [
        (LEFT, 4.6),
        (LEFT, 8.3),
        (LEFT, 12.1),
        (NOOK, 17.9),
        (LONG, 23.4),
        (LONG, 27.4),
        (LONG, 31.4),
        (LONG, 35.4),
        (LONG, 39.0),
    ] {
        let [a, b] = [from + 0.13, RIGHT - 0.13];
        SITE.cuboid(s, STEEL, [a, b], [low, low + 0.12], [v - 0.06, v + 0.06]);
        SITE.cuboid(s, STEEL, [a, b], [high - 0.02, high + 0.1], [v - 0.05, v + 0.05]);
        let f = SITE.facing(v);
        let count = 8;
        let at = |i: usize| a + (b - a) * i as f32 / count as f32;
        for i in 0..count {
            let y = if (i < count / 2) == (i % 2 == 0) {
                [low + 0.1, high]
            } else {
                [high, low + 0.1]
            };
            bar(s, STEEL, f, [at(i), y[0]], [at(i + 1), y[1]], 0.07, [-0.03, 0.03]);
        }
        SITE.cuboid(
            s,
            STEEL,
            [middle(a, b) - 0.04, middle(a, b) + 0.04],
            [low + 0.1, high],
            [v - 0.045, v + 0.045],
        );
    }
}
