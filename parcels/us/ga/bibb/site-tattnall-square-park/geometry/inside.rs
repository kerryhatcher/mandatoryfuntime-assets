//! The insides of the pickleball house and the restrooms. No picture of either was found: all of it is made up.

use super::{
    buildings::{HOUSE, RESTROOMS},
    *,
};

/// The floor of the house, which is level with its north door, and of the restrooms.
pub const HOUSE_FLOOR: f32 = 33.32;
pub const WASH_FLOOR: f32 = 31.62;

/// Half the opening of the double doors of the house.
pub const WAY: f32 = 1.03;
/// The doors of the restrooms: how far each is from the middle.
pub const WASH_DOOR: f32 = 2.2;
const HOUSE_X: f32 = (HOUSE[0] + HOUSE[2]) / 2.0;
const WASH_X: f32 = (RESTROOMS[0] + RESTROOMS[2]) / 2.0;

pub fn doors() -> Vec<Door> {
    let mut all = Vec::new();
    for (ids, z, into) in [
        (
            ["pickleball_north_west", "pickleball_north_east"],
            HOUSE[1] + 0.1,
            Vec2::Y,
        ),
        (
            ["pickleball_south_west", "pickleball_south_east"],
            HOUSE[3] - 0.1,
            Vec2::NEG_Y,
        ),
    ] {
        for (id, side) in ids.into_iter().zip([-1.0, 1.0]) {
            all.push(Door {
                id,
                label: "Pickleball house door",
                hinge: Vec3::new(HOUSE_X + side * 1.0, HOUSE_FLOOR, z),
                along: vec2(-side, 0.0),
                into,
                width: 0.99,
                height: 2.1,
                mat: Mat::Maroon,
                panes: 1,
                open: false,
            });
        }
    }
    for (id, label, side) in [
        ("restroom_men", "Men's restroom door", -1.0),
        ("restroom_women", "Women's restroom door", 1.0),
    ] {
        all.push(Door {
            id,
            label,
            hinge: Vec3::new(WASH_X + side * WASH_DOOR + 0.46, WASH_FLOOR, RESTROOMS[3] - 0.1),
            along: Vec2::NEG_X,
            into: Vec2::NEG_Y,
            width: 0.92,
            height: 2.08,
            mat: Mat::Maroon,
            panes: 0,
            open: false,
        });
    }
    all
}
