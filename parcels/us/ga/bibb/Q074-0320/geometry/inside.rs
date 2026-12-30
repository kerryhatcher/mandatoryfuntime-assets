//! The rooms: a vestibule, a small room in the tower, and the sanctuary. What the sanctuary looks like is from a photo
//! that was taken from its back in 2016. The two small rooms are made up.

use super::*;

pub fn doors() -> Vec<Door> {
    let front = |id, side: f32| {
        let at = SITE.at(MIDDLE + side * 0.73, V0 + 0.12);
        Door {
            id,
            label: "Church door",
            hinge: Vec3::new(at.x, FLOOR, at.y),
            along: SITE.0.u * -side,
            into: SITE.0.v,
            width: 0.72,
            height: 2.28,
            mat: Mat::OakFloor,
            panes: 0,
            open: false,
        }
    };
    vec![
        front("washington_presbyterian_left", -1.0),
        front("washington_presbyterian_right", 1.0),
    ]
}
