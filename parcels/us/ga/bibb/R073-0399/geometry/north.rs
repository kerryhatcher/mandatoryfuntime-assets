//! The north half of the main floor as it was planned and opened in 1916: the dining room, which was for white people
//! only, the kitchen, and at the back the Colored waiting room with its own ticket windows, lunch room and restrooms.
//! Black travelers were kept out of all the rest. The rooms are built where they were and as carefully as the others.
//!
//! The walls, doors, benches, tables and counters are from the plan in the Railway Age Gazette of 30 March 1917. One
//! metre on it is known by the length of the building. No photo of these rooms was found, so what they were made of and how
//! high they were is a guess, after the main waiting room. See `docs/research/terminal-station-1917.md`.

use super::{plan::*, *};

/// The faces of the wall along the middle of this half: the rooms for white people are west of it.
const SPINE: [f32; 2] = [587.85, 588.15];
/// The south end of all these rooms, at the side rooms of the lobby.
const SOUTH: f32 = MIDDLE - SIDE - THICK;

const LUNCH: f32 = 128.2;

const STORES: f32 = 119.1;

/// Places that a visitor must be able to walk to.

/// The way in from the covered way: the middle of its two doors along x.
pub(super) const ENTRANCE: f32 = 590.0;
/// The ways from the Colored waiting room to the women's room, the men's room and the lunch room, along z.
const WAYS: [f32; 3] = [115.4, 119.9, 124.6];
/// The door between the dining room and the kitchen, along x.
const SERVICE: f32 = 579.6;
/// The door from the kitchen to the stores, along x.
const STORE_DOOR: f32 = 579.0;

/// A door in a wall. `at` is the middle of the doorway, and `leaves` how many share it.
#[allow(clippy::too_many_arguments)]
fn leaves(
    id: [&'static str; 2],
    label: &'static str,
    at: Vec2,
    along: Vec2,
    into: Vec2,
    wide: f32,
    mat: Mat,
    panes: usize,
) -> [Door; 2] {
    [(id[0], -1.0), (id[1], 1.0)].map(|(id, side)| {
        let hinge = at + along * side * wide;
        Door {
            id,
            label,
            hinge: Vec3::new(hinge.x, floor() + 0.01, hinge.y),
            along: -along * side,
            into,
            width: wide,
            height: 2.45,
            mat,
            panes,
            open: false,
        }
    })
}

pub(super) fn doors() -> Vec<Door> {
    let spine = (SPINE[0] + SPINE[1]) / 2.0;
    let one = |id, label, at: Vec2, along: Vec2, into| {
        let hinge = at - along * 0.5;
        Door {
            id,
            label,
            hinge: Vec3::new(hinge.x, floor() + 0.01, hinge.y),
            along,
            into,
            width: 1.0,
            height: 2.45,
            mat: Mat::Pine,
            panes: 0,
            open: false,
        }
    };
    let mut doors = Vec::new();
    // The old id of the door to the room that was guessed before.
    doors.extend(leaves(
        ["station-colored-room", "station-colored-room-2"],
        "Door to the Colored waiting room",
        vec2(ENTRANCE, 112.25),
        Vec2::X,
        Vec2::Y,
        1.1,
        Mat::OakFloor,
        1,
    ));
    doors.push(one(
        "station-colored-women",
        "Door to the Colored women's room",
        vec2(spine, WAYS[0]),
        Vec2::Y,
        Vec2::NEG_X,
    ));
    doors.push(one(
        "station-colored-men",
        "Door to the Colored men's room",
        vec2(spine, WAYS[1]),
        Vec2::Y,
        Vec2::NEG_X,
    ));
    doors.extend(leaves(
        ["station-lunch-1", "station-lunch-2"],
        "Door to the lunch room",
        vec2(spine, WAYS[2]),
        Vec2::Y,
        Vec2::NEG_X,
        0.8,
        Mat::OakFloor,
        1,
    ));
    doors.extend(leaves(
        ["station-dining-1", "station-dining-2"],
        "Door to the dining room",
        vec2(NAVE, SOUTH + THICK / 2.0),
        Vec2::X,
        Vec2::NEG_Y,
        1.1,
        Mat::OakFloor,
        2,
    ));
    doors.push(one(
        "station-barber",
        "Door to the kitchen",
        vec2(SERVICE, LUNCH),
        Vec2::X,
        Vec2::NEG_Y,
    ));
    doors.push(one(
        "station-stores",
        "Door to the Pullman supplies",
        vec2(STORE_DOOR, STORES),
        Vec2::X,
        Vec2::NEG_Y,
    ));
    doors
}
