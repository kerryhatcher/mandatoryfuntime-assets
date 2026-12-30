//! The rooms. An interview filmed there shows a meeting room behind glass, and a carpeted room next to it. Where they
//! are, and everything else, is made up to suit an office of a dozen people.

use super::*;

pub fn doors() -> Vec<Door> {
    let door = |id, label, [u, v]: [f32; 2], along: Vec2, into: Vec2, width, panes| {
        let turn = |d: Vec2| SITE.0.u * d.x + SITE.0.v * d.y;
        Door {
            id,
            label,
            hinge: SITE.p3(u, FLOOR, v),
            along: turn(along),
            into: turn(into),
            width,
            height: outside::BAR - FLOOR - 0.08,
            mat: Mat::Trim,
            panes,
            open: false,
        }
    };
    let [[a, b], [c, d]] = outside::DOORS;
    vec![
        door(
            "chamber_front_east",
            "Front door",
            [a + 0.11, 0.25],
            Vec2::X,
            Vec2::Y,
            (b - a) / 2.0 - 0.12,
            1,
        ),
        door(
            "chamber_front_west",
            "Front door",
            [b - 0.07, 0.25],
            -Vec2::X,
            Vec2::Y,
            (b - a) / 2.0 - 0.09,
            1,
        ),
        door(
            "chamber_second",
            "Second door",
            [d - 0.07, 0.25],
            -Vec2::X,
            Vec2::Y,
            d - c - 0.17,
            1,
        ),
    ]
}
