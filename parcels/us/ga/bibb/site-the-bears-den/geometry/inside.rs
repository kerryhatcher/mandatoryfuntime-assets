//! The rooms: a serving room with a cafeteria line, the dining room, the front deck that was closed in, the kitchen
//! and the take-out shop. How the rooms look is from visitors' photos, and which rooms there are from the founder's
//! account of 2009. Where the walls between them stand is made up to fit both.

use super::{yard::DECK, *};

pub const CEILING: f32 = 30.35;

/// The middles of the outer walls are this far in from their boards.
const IN: f32 = 0.12;
/// The wall of the kitchen, and the wall between the serving room and the dining room.
const KITCHEN_WALL: f32 = 1234.4;

/// The small room with the washroom.
const WASH: [f32; 4] = [-833.9, KITCHEN_WALL, MAIN[2] - IN, 1236.9];

/// The front doors, and the door of the shop.
pub const FRONT: [f32; 2] = [(ENTRY[0] + ENTRY[2]) / 2.0 - 0.92, (ENTRY[0] + ENTRY[2]) / 2.0 + 0.92];
pub const SHOP: [f32; 2] = [1244.52, 1245.58];

pub fn doors() -> Vec<Door> {
    let z = ENTRY[3] - IN;
    let wide = (FRONT[1] - FRONT[0]) / 2.0 - 0.035;

    let leaf = |id, x: f32, along: Vec2| Door {
        id,
        label: "Skillet Finch Kitchen front door",
        hinge: Vec3::new(x, FLOOR, z),
        along,
        into: Vec2::NEG_Y,
        width: wide,
        height: 2.1,
        mat: Mat::Steel,
        panes: 1,
        open: false,
    };
    vec![
        leaf("bears_den_front_west", FRONT[0] + 0.03, Vec2::X),
        leaf("bears_den_front_east", FRONT[1] - 0.03, Vec2::NEG_X),
        Door {
            id: "bears_den_shop",
            label: "Take-out shop door",
            hinge: Vec3::new(CORNER[2] - IN, DECK, SHOP[1] - 0.03),
            along: Vec2::NEG_Y,
            into: Vec2::NEG_X,
            width: SHOP[1] - SHOP[0] - 0.06,
            height: 2.1,
            mat: Mat::Steel,
            panes: 1,
            open: false,
        },
        Door {
            id: "bears_den_washroom",
            label: "Washroom door",
            hinge: Vec3::new(WASH[0], FLOOR, WASH[3] - 0.18),
            along: Vec2::NEG_Y,
            into: Vec2::X,
            width: 0.9,
            height: 2.05,
            mat: Mat::Trim,
            panes: 0,
            open: false,
        },
    ]
}
