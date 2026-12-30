//! All that can be gone into: the stair from the street, the landing with an office, the hall with its balcony, and the iron
//! walk over the garden with its stair.

use super::*;

/// The great windows on Poplar Street: their middles, half their width, and the heights of their heads at both sides.
pub const BAYS: [f32; 3] = [17.85, 22.4, 26.95];
pub const HALF_BAY: f32 = 1.12;
pub const HEADS: [[f32; 2]; 3] = [[16.1, 17.05], [17.75, 17.75], [17.05, 16.1]];

/// The arched windows on the walk.
pub const ARCHED: [f32; 3] = [10.2, 13.6, 17.0];
/// The door to it: the wall, and from and to.
pub const WALK_DOOR: [f32; 3] = [DEEP - 0.1, 19.2, 20.24];

pub fn doors() -> [Door; 6] {
    let leaf = |id, label, u: f32, y: f32, v: f32, way: f32, into: Vec2, size: [f32; 2], mat, panes| Door {
        id,
        label,
        hinge: SITE.p3(u, y, v),
        along: SITE.0.u * way,
        into,
        width: size[0],
        height: size[1],
        mat,
        panes,
        open: false,
    };
    let v = SITE.0.v;
    [
        leaf(
            "armory_n",
            "Armory",
            MIDDLE - 0.74,
            FLOOR,
            0.15,
            1.0,
            v,
            [0.735, 2.35],
            Mat::WhitePaint,
            1,
        ),
        leaf(
            "armory_s",
            "Armory",
            MIDDLE + 0.74,
            FLOOR,
            0.15,
            -1.0,
            v,
            [0.735, 2.35],
            Mat::WhitePaint,
            1,
        ),
        leaf(
            "armory_hall_n",
            "The hall",
            MIDDLE - 0.915,
            UPPER,
            15.22,
            1.0,
            v,
            [0.91, 2.4],
            Mat::Trim,
            0,
        ),
        leaf(
            "armory_hall_s",
            "The hall",
            MIDDLE + 0.915,
            UPPER,
            15.22,
            -1.0,
            v,
            [0.91, 2.4],
            Mat::Trim,
            0,
        ),
        leaf(
            "armory_office",
            "Office",
            18.035,
            UPPER,
            10.54,
            1.0,
            -v,
            [1.045, 2.25],
            Mat::Trim,
            0,
        ),
        leaf(
            "armory_walk",
            "Iron walk",
            WALK_DOOR[2] - 0.01,
            UPPER,
            29.45,
            -1.0,
            -v,
            [1.02, 2.25],
            Mat::Trim,
            1,
        ),
    ]
}
