//! The flat over the shop as it is drawn in the plan: a stair behind the door 619 to a foyer at the back, a bedroom with a
//! closet, a niche for the laundry, a bathroom, and one room for living and cooking on the street.

use super::*;

pub fn door() -> Door {
    Door {
        id: "poplar_617_flat",
        label: "619 Poplar",
        hinge: SITE.p3(1.69, FLOOR, front::BACK),
        along: -SITE.0.u,
        into: -SITE.0.v,
        width: 0.92,
        height: 2.13,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    }
}
