//! The flat behind the western shop window: a long passage by the brick wall, a kitchen, and a room with old prism glass.

use super::*;

const ENTRY: [f32; 2] = [8.72, 9.76];

pub fn door() -> Door {
    Door {
        id: "dannenberg_west_103",
        label: "Flat 103",
        hinge: SITE.p3(ENTRY[0] + 0.05, FLOOR, NORTH),
        along: SITE.0.u,
        into: -SITE.0.v,
        width: 0.93,
        height: 2.05,
        mat: Mat::Terracotta,
        panes: 0,
        open: false,
    }
}
