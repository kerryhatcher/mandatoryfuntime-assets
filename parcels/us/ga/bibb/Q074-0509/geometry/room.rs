//! The front room of 1090, once a coffee house and now a flower studio, and the smaller one beside it.

use super::*;

const HALF: f32 = 0.52;
const HIGH: f32 = 2.2;

pub fn doors() -> Vec<Door> {
    vec![Door {
        id: "wash1090_front",
        label: "Front door",
        hinge: SITE.p3(DOOR - HALF + 0.045, FLOOR, 0.2),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 2.0 * HALF - 0.07,
        height: HIGH - 0.01,
        mat: Mat::Charcoal,
        panes: ALL_GLASS + 1,
        open: false,
    }]
}
