//! The room at the front of the western wing on the lower floor, which lies partly in the ground.

use super::*;

/// The room, and its ceiling.
pub const ROOM: [f32; 4] = [0.25, 0.25, 5.25, 6.7];

/// The door to the drive: its middle, half its width and its height.
pub const DOOR: [f32; 3] = [3.6, 0.45, 2.0];
/// The windows on both sides of the door.
pub const WINDOWS: [f32; 2] = [1.43, 5.75];

/// A step below the drive where that meets the wall. A few metres out the ground is lower, and a floor taken from there leaves no room for a head in the door.
pub fn floor() -> f32 {
    static FLOOR: LazyLock<f32> = LazyLock::new(|| map::ground(SITE.at(-0.05, DOOR[0])) - 0.12);
    *FLOOR
}

pub fn doors() -> Vec<Door> {
    let [v, half, high] = DOOR;
    vec![Door {
        id: "wash853_lower",
        label: "Door to the lower floor",
        hinge: SITE.p3(0.05, floor(), v - half + 0.045),
        along: SITE.0.v,
        into: SITE.0.u,
        width: 2.0 * half - 0.07,
        height: high - 0.01,
        mat: Mat::PaintGrey,
        panes: 1,
        open: false,
    }]
}

pub fn cellar() -> (Vec<[f32; 2]>, f32) {
    let [a, b, c, d] = ROOM;
    (SITE.plan([a - 0.2, b, c, d]), floor())
}

/// The outer wall on the drive, below the ledge, in pieces round the door, with the frame of the door.
pub fn outer(s: &mut Scene) {
    let f = SITE.left(0.0);
    let [v, half, high] = DOOR;
    let (top, head) = (FLOOR - 0.2, floor() + high);
    for u in [[-9.9, -v - half], [half - v, 0.0]] {
        slab(s, WHITE, f, u, [FOOT, top], [-0.2, 0.0]);
    }
    slab(s, WHITE, f, [-v - half, half - v], [head, top], [-0.2, 0.0]);
    for x in [-v - half - 0.07, half - v + 0.07] {
        slab(s, TRIM, f, [x - 0.07, x + 0.07], [FOOT, head + 0.14], [0.0, 0.04]);
    }
    slab(s, TRIM, f, [-v - half, half - v], [head, head + 0.14], [0.0, 0.04]);
    // The lamp beside it.
    slab(
        s,
        C(0x25262a),
        f,
        [0.62 - v, 0.78 - v],
        [head - 0.72, head - 0.45],
        [0.0, 0.14],
    );
}
