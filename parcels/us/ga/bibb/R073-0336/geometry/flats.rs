//! Three flats: one on the corner over the shops, one under narrow windows behind, and one with windows to the gallery.

use super::*;

/// The flat on the north side of the hall and the one behind, from and to along the hall.
pub const NORTH: [f32; 2] = [19.0, 29.0];
pub const REAR: [f32; 2] = [46.9, 55.4];
/// Gaps in the walls of the hall: the front doors, and the windows of the north flat.
pub const A_DOOR: [f32; 2] = [8.3, 9.3];
pub const C_DOOR: [f32; 2] = [20.4, 21.4];

const B_DOOR: [f32; 2] = [47.4, 48.4];
/// Where the flats behind the hall's south wall start.
const SIDE: f32 = 19.5;

pub fn doors() -> Vec<Door> {
    let door = |id, label, at: [f32; 2], y: f32, into: f32| Door {
        id,
        label,
        hinge: SITE.p3(at[0], y, at[1]),
        along: turn(Vec2::Y),
        into: turn(Vec2::new(into, 0.0)),
        width: 0.9,
        height: 2.05,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    vec![
        door(
            "dannenberg_flat_a",
            "Corner flat",
            [HALL[1], A_DOOR[0] + 0.05],
            FLOORS[2],
            1.0,
        ),
        door(
            "dannenberg_flat_b",
            "Flat behind the hall",
            [SIDE - 0.05, B_DOOR[0] + 0.05],
            FLOORS[1],
            1.0,
        ),
        door(
            "dannenberg_flat_c",
            "Flat by the gallery",
            [HALL[0], C_DOOR[0] + 0.05],
            FLOORS[1],
            -1.0,
        ),
    ]
}
