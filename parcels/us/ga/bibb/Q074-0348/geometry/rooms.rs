//! The inside: a hall from front to back with an arch in its middle, a curved stair behind that, and two rooms on each side
//! on both floors. The rooms at the back open beside the stair.

use super::*;

/// The floor upstairs, both ceilings, and how thick the outer walls are.
pub const SECOND: f32 = 26.8;
const THICK: f32 = 0.4;

/// Half the width of the hall, the middle of the walls beside it, and the wall between the rooms at the front and the back.
const HALL: f32 = 1.5;
const SIDE: f32 = HALL + 0.075;

/// The front door: half its width, and its height.
pub const DOOR: [f32; 2] = [0.53, 2.3];
/// Where the doors of the rooms are, along the hall.
const DOORS: [f32; 2] = [294.4, 290.9];
const WIDE: f32 = 1.0;

pub fn doors() -> Vec<Door> {
    let mut all = vec![Door {
        id: "poe_front",
        label: "Front door",
        hinge: Vec3::new(MIDDLE - DOOR[0] + 0.025, FLOOR, FRONT - 0.07),
        along: Vec2::X,
        into: -Vec2::Y,
        width: 2.0 * DOOR[0] - 0.05,
        height: DOOR[1] - 0.01,
        mat: Mat::BrownShingle,
        panes: 0,
        open: false,
    }];
    let ids = [
        ["poe_parlor_w", "poe_back_w", "poe_parlor_e", "poe_back_e"],
        ["poe_bed_w", "poe_bed_back_w", "poe_bed_e", "poe_bed_back_e"],
    ];
    for (ids, y) in ids.into_iter().zip([FLOOR, SECOND]) {
        for (k, id) in ids.into_iter().enumerate() {
            let way = if k < 2 { -1.0 } else { 1.0 };
            all.push(Door {
                id,
                label: "Room",
                hinge: Vec3::new(MIDDLE + way * (SIDE + 0.03), y, DOORS[k % 2] - WIDE / 2.0 + 0.025),
                along: Vec2::Y,
                into: Vec2::X * way,
                width: WIDE - 0.05,
                height: 2.14,
                mat: Mat::Trim,
                panes: 0,
                open: true,
            });
        }
    }
    all
}

/// The walls over the floor of the portico, round the doorway: `BLOCKS` has them, but for the piece over the door.
pub fn outer() -> [[f32; 4]; 5] {
    [
        [WEST, BACK, WEST + THICK, FRONT],
        [EAST - THICK, BACK, EAST, FRONT],
        [WEST + THICK, BACK, EAST - THICK, BACK + THICK],
        [WEST + THICK, FRONT - THICK, MIDDLE - DOOR[0], FRONT],
        [MIDDLE + DOOR[0], FRONT - THICK, EAST - THICK, FRONT],
    ]
}
