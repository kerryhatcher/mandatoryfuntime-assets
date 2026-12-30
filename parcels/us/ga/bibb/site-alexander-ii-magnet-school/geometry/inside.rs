//! The inside of the old schoolhouse. **All of it is made up.** No plan or picture of it is published, and it is a
//! working school, so these are the rooms that a schoolhouse of 1901 of this shape could have, and not the real ones:
//! a hall from front to back with two stairs, and four rooms on each of two floors.

use glam::vec2;

use super::*;

/// The upper floor, and the ceilings: of the rooms below, of the rooms above, and of the upper hall, whose back part
/// is under a lower roof.
const UPPER: f32 = 37.9;

/// The middles of the walls between the hall and the rooms, and between the front rooms and the back ones.
const HALL_NORTH: f32 = NORTH_FRONT[3];
const HALL_SOUTH: f32 = SOUTH_FRONT[1];

/// Where the doors of the front rooms and of the back rooms are, along x.
const FRONT_DOOR: f32 = -972.65;
const BACK_DOOR: f32 = -959.35;

#[derive(Clone, Copy, PartialEq)]
enum Use {
    Class,
    Office,
    Art,
    Library,
    Music,
}

/// The middle of each room's door, and the way into the room.
fn way_in(room: usize) -> (Vec2, f32) {
    [
        (vec2(FRONT_DOOR, HALL_NORTH), -1.0),
        (vec2(FRONT_DOOR, HALL_SOUTH), 1.0),
        (vec2(BACK_DOOR, NORTH_BACK[3]), -1.0),
        (vec2(BACK_DOOR, SOUTH_BACK[1]), 1.0),
    ][room]
}

pub fn doors() -> Vec<Door> {
    const IDS: [[&str; 4]; 2] = [
        [
            "alexander_room_1",
            "alexander_office",
            "alexander_art",
            "alexander_room_2",
        ],
        [
            "alexander_library",
            "alexander_room_3",
            "alexander_room_4",
            "alexander_music",
        ],
    ];
    let leaf = |id, side: f32| Door {
        id,
        label: "School front door",
        hinge: Vec3::new(RECESS[2] + 0.12, FLOOR, MIDDLE + side * 0.83),
        along: vec2(0.0, -side),
        into: Vec2::X,
        width: 0.82,
        height: 2.08,
        mat: Mat::Ivy,
        panes: 0,
        open: false,
    };
    let mut all = vec![leaf("alexander_front_north", -1.0), leaf("alexander_front_south", 1.0)];
    for (level, floor) in [FLOOR, UPPER].into_iter().enumerate() {
        for (room, id) in IDS[level].into_iter().enumerate() {
            let (at, into) = way_in(room);
            all.push(Door {
                id,
                label: "Classroom door",
                hinge: Vec3::new(at.x + 0.46, floor, at.y),
                along: Vec2::NEG_X,
                into: vec2(0.0, into),
                width: 0.92,
                height: 2.1,
                mat: Mat::Pine,
                panes: 1,
                open: level == 0 && room == 0,
            });
        }
    }
    all
}

/// A room as seen from its board: distances from the board, and across the room.
#[derive(Clone, Copy)]
struct Board {
    plan: [f32; 4],
    ahead: f32,
}
