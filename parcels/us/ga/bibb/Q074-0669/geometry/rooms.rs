//! The office on the main floor of number 971: a reception at the front, a corridor with offices on both sides, two restrooms, a
//! conference room and two shared work rooms. The lease of 2022 names these rooms, but not how they lie: that is made up.

use super::*;

/// The front door: its middle, half its width and its height.
pub const DOOR: [f32; 3] = [5.8, 0.52, 2.1];
pub const CEILING: f32 = 30.7;

pub fn doors() -> Vec<Door> {
    let [u, half, high] = DOOR;
    vec![Door {
        id: "wash971_west",
        label: "Office door",
        hinge: SITE.p3(u - half + 0.045, FLOOR, BRICKS + 0.05),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 2.0 * half - 0.07,
        height: high - 0.01,
        mat: Mat::Charcoal,
        panes: 1,
        open: false,
    }]
}
