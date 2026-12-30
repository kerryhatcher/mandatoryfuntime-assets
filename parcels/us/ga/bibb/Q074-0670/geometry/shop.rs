//! The empty shop as it is drawn in the plan: one room with a counter, a kitchenette at the back, and a restroom and a store
//! beside it.

use super::*;

/// The doors of the store and the restroom, along the partition.
const STORE: [f32; 2] = [7.0, 8.0];
const REST: [f32; 2] = [8.38, 9.36];

fn inside(id: &'static str, label: &'static str, v: f32, way: f32, width: f32) -> Door {
    Door {
        id,
        label,
        hinge: SITE.p3(3.015, FLOOR, v),
        along: SITE.0.v * way,
        into: -SITE.0.u,
        width,
        height: 2.05,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    }
}
pub fn restroom() -> Door {
    inside("poplar_617_restroom", "Restroom", REST[0] + 0.03, 1.0, 0.92)
}
pub fn storage() -> Door {
    inside("poplar_617_storage", "Storage", STORE[1] - 0.03, -1.0, 0.94)
}
