//! The entrance: a lobby with a floor of dark tiles between the two shops, glass cases that narrow it, and the doors to
//! the hall.

use super::*;

const DOORS: f32 = 12.9;

const INNER: [f32; 2] = [14.45, 16.35];

pub fn doors() -> Vec<Door> {
    let door = |id, label, at: [f32; 2], along: f32, width: f32, mat, panes| Door {
        id,
        label,
        hinge: SITE.p3(at[0], FLOORS[1], at[1]),
        along: turn(Vec2::new(along, 0.0)),
        into: turn(Vec2::Y),
        width,
        height: 2.42,
        mat,
        panes,
        open: false,
    };
    let [a, b] = front::WAY;
    vec![
        door(
            "dannenberg_street_l",
            "Twin Gable Lofts",
            [a + 0.12, 0.2],
            1.0,
            0.88,
            Mat::Putty,
            1,
        ),
        door(
            "dannenberg_street_r",
            "Twin Gable Lofts",
            [b - 0.12, 0.2],
            -1.0,
            0.88,
            Mat::Putty,
            1,
        ),
        door(
            "dannenberg_hall_l",
            "Hall",
            [INNER[0], DOORS],
            1.0,
            0.95,
            Mat::Charcoal,
            1,
        ),
        door(
            "dannenberg_hall_r",
            "Hall",
            [INNER[1], DOORS],
            -1.0,
            0.95,
            Mat::Charcoal,
            1,
        ),
    ]
}
