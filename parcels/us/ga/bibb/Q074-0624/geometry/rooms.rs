//! The rooms. Below: hall with the stair, two parlours, pantry, bath and kitchen, and a white room in the low part. Above: four
//! bedrooms, a bath and a small room beside it.

use super::*;

/// An opening in a wall: from and to along the map's axis, and how high its top is above the floor.
pub type Way = (f32, f32, f32);
/// A wall between rooms: from, to, and its openings. It runs along `u` or `v`, and openings are places on that axis.
pub type Inner = ([f32; 2], [f32; 2], &'static [Way]);

pub fn doors() -> Vec<Door> {
    vec![
        Door {
            id: "high902_front",
            label: "Front door",
            hinge: SITE.p3(DOOR + HALF - 0.07, FLOOR, 0.1),
            along: -SITE.0.u,
            into: SITE.0.v,
            width: 2.0 * HALF - 0.12,
            height: HIGH - 0.02,
            mat: Mat::Charcoal,
            panes: 1,
            open: false,
        },
        Door {
            id: "high902_back",
            label: "Back door",
            hinge: SITE.p3(BACK_DOOR - 0.43, FLOOR, REAR - 0.06),
            along: SITE.0.u,
            into: -SITE.0.v,
            width: 0.88,
            height: 2.08,
            mat: Mat::Cream,
            panes: 1,
            open: false,
        },
    ]
}

/// A fireplace: the wall that it is on, the middle along that wall, the floor, and how it looks.
#[derive(Clone, Copy)]
struct Mantel {
    /// Where the wall's face is, and which way the fire looks: `(across u, place, towards)`.
    on_u: bool,
    wall: f32,
    way: f32,
    at: f32,
    floor: f32,
    top: f32,
    wood: u32,
    tile: u32,
    /// How high the part over the shelf goes, with a mirror in it, or 0.
    over: f32,
    gilt: bool,
}
