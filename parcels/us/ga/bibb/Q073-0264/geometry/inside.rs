//! The rooms. On the main floor are the vestibule, the sanctuary with its platform and two restrooms; at Orange Street, a little
//! lower, the lobby with the lift; and below, the fellowship hall, three classrooms, a kitchen and a restroom.

use super::*;

/// The stairs to the basement: the middle of the upper flight along the front, and of the lower one, from the front in.
pub const FLIGHT: f32 = 1.12;
pub const DOWN: f32 = 3.75;

/// The steps from the lobby up to the sanctuary.
pub const UP: f32 = 3.9;
pub const RESTROOMS: [f32; 2] = [11.7, 13.5];

const TALL: f32 = 2.1;

pub fn doors() -> Vec<Door> {
    let front = |id, side: f32| Door {
        id,
        label: "Church door",
        hinge: SITE.p3(MIDDLE + side * (DOORWAY[0] - 0.07), FLOOR, PORTAL[1] + 0.14),
        along: SITE.0.u * -side,
        into: SITE.0.v,
        width: DOORWAY[0] - 0.08,
        height: DOORWAY[1] - 0.04,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    let rest = |id, u: f32| Door {
        id,
        label: "Restroom",
        hinge: SITE.p3(u - 0.39, FLOOR, 3.44),
        along: SITE.0.u,
        into: -SITE.0.v,
        width: 0.78,
        height: TALL - 0.04,
        mat: Mat::OakFloor,
        panes: 0,
        open: false,
    };
    vec![
        front("high_street_church_left", -1.0),
        front("high_street_church_right", 1.0),
        rest("high_street_church_restroom_a", RESTROOMS[0]),
        rest("high_street_church_restroom_b", RESTROOMS[1]),
        Door {
            id: "high_street_church_orange",
            label: "Church door",
            hinge: SITE.p3(NW[0] + 0.14, LOW, SIDE_DOOR + 0.48),
            along: -SITE.0.v,
            into: SITE.0.u,
            width: 0.96,
            height: 2.11,
            mat: Mat::Cream,
            panes: 0,
            open: false,
        },
    ]
}
