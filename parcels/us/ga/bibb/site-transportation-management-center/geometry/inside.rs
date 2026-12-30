//! The rooms. Round the operations room, which is two storeys high, lie the lobby with the stairs on the south, the hall on the west, a workshop
//! on the north and the network room behind glass on the east. Upstairs an open office looks down through glass, with a meeting room beside it.

use super::*;

const PALE: Ink = C(0xd9d8d0);
const BLUE: Ink = C(0x5b7386);
const DARK: Ink = C(0x33383d);

/// The ceiling of the operations room.
const LOFTY: f32 = 9.92;

fn south(u: f32, d: f32) -> Vec2 {
    on(SOUTH, SOUTH_WAY, SOUTH_OUT, u, d)
}
fn east(u: f32, d: f32) -> Vec2 {
    on(EAST, EAST_WAY, EAST_OUT, u, d)
}
fn shape<const N: usize>(all: [Vec2; N]) -> Vec<[f32; 2]> {
    wound(all.map(Into::into).to_vec())
}

/// The ground floor in convex pieces that overlap, with the floors of the entrances.
pub fn pieces() -> Vec<Vec<[f32; 2]>> {
    vec![
        rect([328.95, 817.35, 339.6, 837.95]),
        rect([339.4, 817.35, 351.2, 837.9]),
        shape([
            vec2(351.0, 826.0),
            vec2(351.22, 826.0),
            east(10.4, -0.15),
            vec2(351.0, 838.3),
        ]),
        shape([
            vec2(339.4, 837.7),
            vec2(339.5, 837.95),
            south(10.2, -0.15),
            vec2(351.2, 838.3),
            vec2(351.2, 837.7),
        ]),
        round_floor(),
    ]
}
fn round_floor() -> Vec<[f32; 2]> {
    outdoors::round(TOWER, 2.9, 24)
}

pub fn runs() -> Vec<Run> {
    let mut all = Vec::new();
    // The round: its fronts look into the operations room. Side `k` has its middle at 30 degrees times `k`.
    for k in 0..12 {
        let (a, b) = (corner((k + 11) % 12, HUB_R), corner(k, HUB_R));
        let long = a.distance(b);
        let inner = |floor| Side {
            trim: DARK,
            ..room(BLUE, floor)
        };
        let outer = |floor| Side {
            trim: DARK,
            ..room(PALE, floor)
        };
        let (foot, floor, holes) = match k {
            // The network room behind glass, with televisions over it.
            0 | 1 | 11 => (
                FOOT,
                FLOOR,
                vec![glass(long / 2.0, long / 2.0 - 0.2, [FLOOR + 0.6, 3.9], 2)],
            ),
            // Open to the lobby, and glass before the office over it.
            2..=4 => (
                CEILING - 0.02,
                UPPER,
                vec![glass(long / 2.0, long / 2.0 - 0.2, [UPPER + 0.45, 8.3], 2)],
            ),
            6 => (
                FOOT,
                FLOOR,
                vec![door(long / 2.0, FLOOR, "tmc_operations", "Operations room", true, true)],
            ),
            _ => (FOOT, FLOOR, vec![]),
        };
        all.push(run(
            a,
            b,
            [inner(floor), outer(floor)],
            [0.1, 0.1],
            [foot, LOFTY],
            holes,
        ));
    }
    let (se, nw, ne, sw) = (
        corner(1, HUB_R + 0.1),
        corner(7, HUB_R + 0.1),
        corner(9, HUB_R + 0.1),
        corner(2, HUB_R + 0.1),
    );
    let split = east(DOOR - HALF - 0.12, -2.32);
    let plain = |floor| [room(PALE, floor), room(PALE, floor)];
    let thin = [0.06, 0.06];
    for (y, floor) in [([FOOT, CEILING + 0.02], FLOOR), ([UPPER - 0.05, HIGH + 0.02], UPPER)] {
        let low = floor == FLOOR;
        let (id, label) = if low {
            ("tmc_workshop", "Workshop")
        } else {
            ("tmc_north_office", "North office")
        };
        all.push(run(
            vec2(329.15, 822.6),
            nw + vec2(0.0, -0.03),
            plain(floor),
            thin,
            y,
            vec![door(3.95, floor, id, label, true, true)],
        ));
        let records = if low {
            vec![]
        } else {
            vec![door(1.7, floor, "tmc_records", "Records", true, false)]
        };
        all.push(run(ne, vec2(ne.x, 817.55), plain(floor), thin, y, records));
        all.push(run(se, split, plain(floor), thin, y, vec![]));
    }
    all.push(run(
        sw,
        south(DOOR - HALF - 0.15, -2.34),
        plain(UPPER),
        thin,
        [UPPER - 0.05, HIGH + 0.02],
        vec![door(1.3, UPPER, "tmc_meeting", "Meeting room", true, true)],
    ));
    // The restroom beside the hall.
    all.push(run(
        vec2(331.7, 822.65),
        vec2(331.7, 825.9),
        plain(FLOOR),
        thin,
        [FOOT, CEILING + 0.02],
        vec![door(2.2, FLOOR, "tmc_restroom", "Restroom", true, true)],
    ));
    all.push(run(
        vec2(329.15, 825.9),
        vec2(331.82, 825.9),
        plain(FLOOR),
        thin,
        [FOOT, CEILING + 0.02],
        vec![],
    ));
    all
}
