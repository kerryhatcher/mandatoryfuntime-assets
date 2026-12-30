//! The rooms, from the plan: living room, dining room and kitchen in one line on the east, two bedrooms with baths on the west.

use super::*;

pub fn doors() -> Vec<Door> {
    vec![Door {
        id: "wash1059_front",
        label: "Front door",
        hinge: SITE.p3(DOOR - HALF + 0.045, FLOOR, 0.05),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 2.0 * HALF - 0.07,
        height: HIGH - 0.01,
        mat: Mat::Trim,
        panes: 2,
        open: false,
    }]
}
