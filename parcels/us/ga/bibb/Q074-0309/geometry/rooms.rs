//! The rooms: living room, hall with the stair, den, dining room, kitchen, bath and laundry; upstairs two bedrooms with a bath
//! each, under the slopes of the roof.

use super::*;

/// The front door: half its width, and its height.
pub const HALF: f32 = 0.52;
pub const HIGH: f32 = 2.1;

/// A wall between rooms: from, to, and the middle of each doorway along it.
pub type Inner = ([f32; 2], [f32; 2], &'static [f32]);

pub fn doors() -> Vec<Door> {
    vec![Door {
        id: "wash1067_front",
        label: "Front door",
        hinge: SITE.p3(DOOR - HALF + 0.045, FLOOR, 0.05),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 2.0 * HALF - 0.07,
        height: HIGH - 0.01,
        mat: Mat::Charcoal,
        panes: 2,
        open: false,
    }]
}
