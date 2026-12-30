//! The rooms: a vestibule, a small room in each tower, and the sanctuary with the organ in its recess. An old photo shows
//! the recess, the plaster and the lamp. The rest is made up.

use super::*;

pub fn doors() -> Vec<Door> {
    let front = |id, side: f32| {
        let at = SITE.at(MIDDLE + side * 0.73, V0 + 0.14);
        Door {
            id,
            label: "Church door",
            hinge: Vec3::new(at.x, FLOOR, at.y),
            along: SITE.0.u * -side,
            into: SITE.0.v,
            width: 0.72,
            height: DOORWAY[1] - 0.06,
            mat: Mat::OakFloor,
            panes: 0,
            open: false,
        }
    };
    vec![front("holsey_temple_left", -1.0), front("holsey_temple_right", 1.0)]
}
