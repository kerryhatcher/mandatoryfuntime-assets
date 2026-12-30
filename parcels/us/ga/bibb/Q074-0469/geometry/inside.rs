//! The inside of City Hall that everybody may see. `plan` has the halls and their walls, from the county's drawings. Here are the stairs,
//! the lobby and the council chamber. The offices, the old jail and the old fire station are in `offices`.
//!
//! Places are block x and z. Heights are above the paving at the foot of the portico, as in the rest of the parcel.

use super::{hall::*, shapes::rectangle, *};
use crate::city::world::{kit::Model, parcel::Door};

/// The floors and the ceilings of the two storeys, and of the lobby and the chamber.
pub const LOW: f32 = -1.35;
pub const LOW_CEILING: f32 = 2.6;
pub const HIGH: f32 = PORCH;

pub const HALL_CEILING: f32 = 6.2;

/// How far a door's hinge is in from the side of its opening, to clear the frame as it swings.
const FRAME: f32 = 0.06;

/// The two flights of the stair, side by side, and where they turn.
pub const DOWN: [f32; 2] = [-180.85, -178.95];

/// The hall to Walton Way, the rooms by the yard and the old jail, up a few steps from the rest of the first floor.
pub const LANE_FLOOR: f32 = -0.45;
/// The rooms under the porch, down a few steps from its door and up a few from the halls.
pub const UNDER_PORCH: f32 = -0.6;
/// The corridor from the cross hall to the old fire station: from and to in x.
pub const CORRIDOR: [f32; 2] = [-182.6, -181.25];
/// Where it goes on as a slope to the old fire station.
pub const CORRIDOR_END: f32 = 392.0;
/// The basement under the jail.
pub const BASE: f32 = -2.65;
/// The first floor of the old fire station, level with its door on First Street, and the landing at its back door.
pub const ANNEX_FLOOR: f32 = -1.15;

/// The way in from the hall: from and to in x.
pub const JAIL_DOOR: [f32; 2] = [-196.27, -195.15];

pub const CHAMBER_WINDOWS: [f32; 5] = [-190.9, -186.9, -185.47, -184.05, -180.0];

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let low = [
        [-195.3, PORTICO_EDGE, -176.2, FRONT],
        [WEST, FRONT, EAST, 383.55],
        [-188.45, 383.55, EAST, 395.5],
    ];
    let at = |plan: [f32; 4], floor: f32| (rectangle(plan), base() + floor);
    low.map(|plan| at(plan, LOW)).to_vec()
}

pub fn doors() -> Vec<Door> {
    let mut doors = Vec::new();
    let glazed = |id, label, hinge, along: Vec2, into: Vec2, width, height| Door {
        id,
        label,
        hinge,
        along,
        into,
        width,
        height,
        mat: Mat::Trim,
        panes: 2,
        open: false,
    };
    for (x, id) in DOORS_X
        .into_iter()
        .zip(["city_hall_front_west", "city_hall_front", "city_hall_front_east"])
    {
        doors.push(glazed(
            id,
            "City Hall front door",
            at(x - 0.59, FRONT + 0.1, HIGH),
            Vec2::X,
            Vec2::Y,
            1.18,
            2.18,
        ));
    }
    let middle = (STREET_DOOR[0] + STREET_DOOR[1]) / 2.0;
    let half = (STREET_DOOR[1] - STREET_DOOR[0]) / 2.0 - FRAME;
    doors.push(glazed(
        "city_hall_street_north",
        "First Street door",
        at(EAST - 0.1, middle - half, LOW),
        Vec2::Y,
        -Vec2::X,
        half,
        2.12,
    ));
    doors.push(glazed(
        "city_hall_street_south",
        "First Street door",
        at(EAST - 0.1, middle + half, LOW),
        -Vec2::Y,
        -Vec2::X,
        half,
        2.12,
    ));
    doors.push(glazed(
        "city_hall_lane",
        "City Hall side door",
        at(WEST + 0.1, LANE_DOOR[0] + FRAME, LANE_FLOOR),
        Vec2::Y,
        Vec2::X,
        LANE_DOOR[1] - LANE_DOOR[0] - 2.0 * FRAME,
        2.14,
    ));
    doors.push(glazed(
        "city_hall_low",
        "City Hall lower door",
        at(LOW_DOOR[0] + 0.05, PORTICO_EDGE + 0.1, 0.1),
        Vec2::X,
        Vec2::Y,
        LOW_DOOR[1] - LOW_DOOR[0] - 0.1,
        2.18,
    ));
    doors.push(glazed(
        "city_hall_records",
        "City Hall records door",
        at(EAST - 0.1, RECORDS_DOOR[0] + FRAME, LOW),
        Vec2::Y,
        -Vec2::X,
        RECORDS_DOOR[1] - RECORDS_DOOR[0] - 2.0 * FRAME,
        2.12,
    ));
    let [from, to] = annex::DOOR;
    let half = (to - from) / 2.0 - FRAME;
    doors.push(glazed(
        "station_front_north",
        "545 First Street door",
        at(annex::FRONT_X - 0.1, from + FRAME, ANNEX_FLOOR),
        Vec2::Y,
        -Vec2::X,
        half,
        2.12,
    ));
    doors.push(glazed(
        "station_front_south",
        "545 First Street door",
        at(annex::FRONT_X - 0.1, to - FRAME, ANNEX_FLOOR),
        -Vec2::Y,
        -Vec2::X,
        half,
        2.12,
    ));
    let steel = |id, label, hinge, [from, to]: [f32; 2]| Door {
        id,
        label,
        hinge,
        along: Vec2::Y,
        into: Vec2::X,
        width: to - from - 0.1,
        height: 2.12,
        mat: Mat::PaintGrey,
        panes: 0,
        open: false,
    };
    doors.push(steel(
        "station_back",
        "545 First Street back door",
        at(-210.7, annex::BACK_DOOR[0] + 0.05, LANE_FLOOR),
        annex::BACK_DOOR,
    ));
    doors.push(steel(
        "city_hall_booking",
        "Old booking entrance",
        at(WEST + 0.1, BOOKING_DOOR[0] + 0.05, LANE_FLOOR),
        BOOKING_DOOR,
    ));
    doors.push(Door {
        id: "city_hall_jail",
        label: "Old jail door",
        hinge: at(JAIL_DOOR[0] + 0.05, 377.0, LANE_FLOOR),
        along: Vec2::X,
        into: Vec2::Y,
        width: 1.03,
        height: 2.12,
        mat: Mat::PaintGrey,
        panes: 0,
        open: false,
    });
    doors.push(Door {
        id: "city_hall_jail_yard",
        label: "Old jail yard door",
        hinge: at(-205.9, JAIL_OUT[0] + 0.04, LANE_FLOOR),
        along: Vec2::Y,
        into: Vec2::X,
        width: JAIL_OUT[1] - JAIL_OUT[0] - 0.08,
        height: 2.12,
        mat: Mat::Charcoal,
        panes: 0,
        open: false,
    });
    doors
}

/// Builds in heights above the paving, and passes them on as heights above the lab's floor.
pub(super) struct Builder {
    pub(super) m: Model,
    pub(super) base: f32,
    /// How thick the walls are that come next.
    thick: f32,
}

/// Block x and z, the ceiling, how bright, and how far it reaches.
pub type Spot = (f32, f32, f32, f32, f32);
/// A lamp, and whether it is one of its own kind and not set in the ceiling like the rest.
pub type Lamp = (Spot, bool);
