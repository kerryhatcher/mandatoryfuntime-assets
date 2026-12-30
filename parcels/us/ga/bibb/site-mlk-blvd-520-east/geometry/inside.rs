//! The corridors, the passages, the stairs and the lift.

use super::*;

/// The floor inside at the ground, in pieces: the body, and the parts that stand forward.
pub fn ground_plans() -> Vec<[f32; 4]> {
    let mut all = vec![[0.1, 0.85, LONG - 0.1, SHY_BACK - 0.1]];
    all.extend(forward(false));
    all
}

/// The floors in the bays, or only in what stands forward on the top floor too.
fn forward(top: bool) -> Vec<[f32; 4]> {
    let mut west = vec![[0.1, NORTH_STAIR - 0.1], [PASSAGE[0] + 0.1, PASSAGE[1] - 0.1]];
    let mut east = vec![[LIFT[0] + 0.1, LOBBY[1] - 0.1], [SOUTH_STAIR + 0.1, LONG - 0.1]];
    if !top {
        west.extend(WEST.map(|(number, [a, b])| [a + 0.1, if number == 28 { LAST_BAY } else { b - BACK_PART } - 0.1]));
        east.extend(EAST.map(|(_, [a, b])| [a + BACK_PART + 0.1, b - 0.1]));
    }
    let west = west.into_iter().map(|[a, b]| [a, 0.1, b, 0.85]);
    west.chain(east.into_iter().map(|[a, b]| [a, SHY_BACK - 0.1, b, DEEP - 0.1]))
        .collect()
}

pub fn doors() -> Vec<Door> {
    let (south, east) = (SITE.0.u, SITE.0.v);
    let door = |id, label, [a, b, _]: [f32; 3], v: f32, into: Vec2| Door {
        id,
        label,
        hinge: SITE.p3(a + 0.05, FLOORS[0], v),
        along: south,
        into,
        width: b - a - 0.1,
        height: outside::HEAD - FLOORS[0] - 0.08,
        mat: Mat::Steel,
        panes: 1,
        open: false,
    };
    vec![
        door("lofts_4_pool", "Lofts, building 4", outside::TO_POOL, 0.12, east),
        door(
            "lofts_4_cars",
            "Lofts, building 4",
            outside::TO_CARS,
            DEEP - 0.12,
            -east,
        ),
    ]
}
