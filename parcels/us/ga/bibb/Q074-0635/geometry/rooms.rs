//! The rooms. Below: hall with the stair, living and dining room, bath, passage, study, kitchen and sunroom. Above: a grey and
//! a pink bedroom, a small room over the front door, a closet under the low roof, and a bath.

use super::{super::high_st_902::rooms::Way, *};

const DOORWAY: f32 = 2.1;

pub const CLOSET_DOOR: Way = (3.7, 4.74, DOORWAY);

pub fn doors() -> Vec<Door> {
    let door = |id, label, hinge, along, into, width, mat, panes| Door {
        id,
        label,
        hinge,
        along,
        into,
        width,
        height: HIGH - 0.12,
        mat,
        panes,
        open: false,
    };
    let (u, v) = (SITE.0.u, SITE.0.v);
    vec![
        Door {
            height: HIGH - 0.03,
            ..door(
                "high910_front",
                "Front door",
                SITE.p3(DOOR + HALF - 0.07, FLOOR, 0.08),
                -u,
                v,
                2.0 * HALF - 0.12,
                Mat::BrownShingle,
                1,
            )
        },
        door(
            "high910_deck",
            "Door to the deck",
            SITE.p3(SUNROOM[0] + 0.07, FLOOR, DECK_DOOR + 0.43),
            -v,
            u,
            0.88,
            Mat::Pine,
            1,
        ),
        door(
            "high910_upper",
            "Door to the outside stair",
            SITE.p3(WIDE - 0.08, SECOND, UPPER_DOOR + 0.43),
            -v,
            -u,
            0.88,
            Mat::Trim,
            1,
        ),
    ]
}

/// A fireplace: the face of its wall, whether it looks to the west (1) or the east (-1), the middle along the wall, and its colours.
struct Hearth {
    wall: f32,
    way: f32,
    at: f32,
    floor: f32,
    wood: u32,
    tile: u32,
    /// The height of the part with a mirror over the shelf, or 0.
    over: f32,
    breast: bool,
}
