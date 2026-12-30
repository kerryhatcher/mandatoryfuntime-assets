//! The rooms: the coffee shop on the street, the lobby, the restaurant and the ballroom a floor up, guest rooms on the fifth floor,
//! and the bar on the sixth.

use super::*;

/// The rooms at the level of Cherry Street, which are dug into the hill.
pub const STREET: [f32; 4] = [12.5, 0.6, 25.4, 17.3];

pub const WELL: [f32; 4] = [16.3, 6.7, 18.55, 11.5];

/// A guest room: `at` is where its corner beside the corridor is, `wide` goes along the corridor and `deep` away from it.
struct Guest {
    at: [f32; 2],
    along: [f32; 2],
    inward: [f32; 2],
    wide: f32,
    deep: f32,
    /// Where its doorway is, along the corridor.
    door: [f32; 2],
}

/// A pair of glass doors: a name for each leaf, what they lead to, the middle of the doorway, the way along the wall and the way in.
fn pair(
    ids: [&'static str; 2],
    label: &'static str,
    middle: Vec2,
    along: Vec2,
    into: Vec2,
    y: f32,
    half: f32,
) -> [Door; 2] {
    let leaf = |id, way: f32| Door {
        id,
        label,
        hinge: (middle - along * way * (half - 0.02)).extend(y).xzy(),
        along: along * way,
        into,
        width: half - 0.03,
        height: 2.2,
        mat: Mat::Charcoal,
        panes: ALL_GLASS + 1,
        open: false,
    };
    [leaf(ids[0], 1.0), leaf(ids[1], -1.0)]
}
pub fn doors() -> Vec<Door> {
    let (a, b) = (SITE.at(0.9, 20.6), SITE.at(3.4, 24.5));
    let along = (b - a).normalize();
    let mut into = along.perp();
    if into.dot(SITE.0.u) < 0.0 {
        into = -into;
    }
    let mut all = Vec::new();
    all.extend(pair(
        ["hotel-cotton-left", "hotel-cotton-right"],
        "Hotel",
        a + along * 2.3 + into * 0.12,
        along,
        into,
        LANDING,
        0.91,
    ));
    all.extend(pair(
        ["hotel-cherry-left", "hotel-cherry-right"],
        "Cherry Street door",
        SITE.at(14.1, 0.66),
        SITE.0.u,
        SITE.0.v,
        FLOORS[0],
        0.91,
    ));
    all.extend(pair(
        ["hotel-terrace-left", "hotel-terrace-right"],
        "Terrace",
        SITE.at(14.5, 24.4),
        SITE.0.u,
        -SITE.0.v,
        FLOORS[5],
        0.91,
    ));
    all.push(Door {
        id: "hotel-coffee",
        label: "Coffee shop",
        hinge: SITE.p3(25.54, FLOORS[0], 4.57),
        along: SITE.0.v,
        into: -SITE.0.u,
        width: 0.98,
        height: 2.12,
        mat: Mat::Charcoal,
        panes: ALL_GLASS + 1,
        open: false,
    });
    all
}
