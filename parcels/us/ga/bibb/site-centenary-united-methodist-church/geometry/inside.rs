//! The rooms: a narthex behind the porches with a stair to the gallery, the sanctuary, its chancel and two vestries.
//! The sanctuary's front, pews, ceiling and colours are from photos of 2025. Where the narthex, the stair, the
//! gallery and the vestries are is made up.

use glam::vec2;

use super::*;

/// The floor of the church is level with its porches.
const FLOOR: f32 = PORCH_FLOOR;

const FRONT: f32 = -955.9;

const VESTRY_DOORS: [f32; 2] = [1550.5, 1564.5];

pub fn doors() -> Vec<Door> {
    let front = |id, z: f32, side: f32| Door {
        id,
        label: "Church door",
        hinge: Vec3::new(BODY[0] + 0.12, FLOOR, z + side * 0.87),
        along: vec2(0.0, -side),
        into: Vec2::X,
        width: 0.86,
        height: 2.6,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    let vestry = |id, z: f32, side: f32| Door {
        id,
        label: "Vestry door",
        hinge: Vec3::new(FRONT + 0.12, FLOOR, z + side * 0.45),
        along: vec2(0.0, -side),
        into: Vec2::X,
        width: 0.9,
        height: 2.1,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    vec![
        front("centenary_north_a", DOORS[0], -1.0),
        front("centenary_north_b", DOORS[0], 1.0),
        front("centenary_south_a", DOORS[1], -1.0),
        front("centenary_south_b", DOORS[1], 1.0),
        vestry("centenary_vestry_north", VESTRY_DOORS[0], 1.0),
        vestry("centenary_vestry_south", VESTRY_DOORS[1], -1.0),
    ]
}
