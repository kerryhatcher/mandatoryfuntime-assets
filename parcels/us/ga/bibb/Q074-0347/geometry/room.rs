//! The living room in the eastern wing, behind the side door of the porch.

use super::*;

/// The side door: its middle, half its width and its height.
pub const DOOR: [f32; 3] = [14.3, 0.52, 2.3];
/// The windows beside the fireplace, the one in the eastern wall, and the fireplace.
pub const BACKS: [f32; 2] = [9.29, 13.7];
pub const EAST: f32 = 10.9;

pub fn doors() -> Vec<Door> {
    let [u, half, high] = DOOR;
    vec![Door {
        id: "wash853_side",
        label: "Side door",
        hinge: SITE.p3(u - half + 0.045, FLOOR, 7.55),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 2.0 * half - 0.07,
        height: high - 0.01,
        mat: Mat::Sage,
        panes: 1,
        open: false,
    }]
}
