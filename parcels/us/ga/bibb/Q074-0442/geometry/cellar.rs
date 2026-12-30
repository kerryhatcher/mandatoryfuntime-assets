//! The basement as it was surveyed: three cellars with no way between them, each with a wooden stair of its own.

use super::*;

/// The floor of the eastern shop is thin, or nobody could stand under it.
const THIN: f32 = 0.15;

/// The stair of the corner shop goes down under that from the street: its head and its landing along `u`, its sides along
/// `v`, and how far it goes on to the north from the landing.
const CORNER: [f32; 2] = [12.14, 14.67];
const SIDES: [f32; 2] = [21.32, HALL[1] - 0.06];

/// The gap for it in the floor, from the one place along `u` to the other.
const TURN: [f32; 2] = [14.35, 15.4];
/// The boxed stair of the shop at the back, from its head to its foot along `u`, and the box.
const BOXED: [f32; 2] = [4.4, 8.4];
pub const BOX: [f32; 4] = [3.32, HALL[1] + 0.06, 7.94, 23.49];
/// The hatch in the floor of the eastern shop, and the foot of its stair, which goes down to the north.
const HATCH: [f32; 4] = [4.67, 18.1, 5.68, 21.5];

/// Steps from `head` down to `foot`, along `u` or along `v`, with boards below them. `across` is from side to side.
struct Steps {
    along_u: bool,
    head: f32,
    foot: f32,
    across: [f32; 2],
    treads: usize,
    /// The heights of the floors above and below.
    high: f32,
    low: f32,
}

/// The floors of the shops above, as outlines round the gaps for the stairs: how high, how thick, and the outline.
pub fn floors_above() -> Vec<(f32, f32, Vec<[f32; 2]>)> {
    let edge = 0.03;
    let (w, r) = (WIDE - edge, REAR - 0.1);
    let rect = |u0: f32, v0: f32, u1: f32, v1: f32| vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    // Slabs end a little behind the faces of the walls that stand on them.
    let (near, middle) = (HALL[0] + 0.05, HALL[1] - 0.05);
    let (from, to) = (BOX[1] - 0.01, BOX[3] + 0.01);
    let [u0, v0, u1, v1] = HATCH;
    let upper = [
        vec![
            [PARTY, 0.1],
            [CUT[0][0], edge],
            [w, CUT[1][1]],
            [w, near],
            [PARTY, near],
        ],
        rect(PARTY, near, CORNER[0], middle),
        rect(CORNER[0], near, TURN[0], SIDES[0] - 0.01),
        rect(PARTY, middle, w, from),
        rect(2.9, HALL[1], PARTY, from),
        rect(2.9, from, BOXED[0], to),
        rect(BOX[2] + 0.01, from, w, to),
        vec![[2.9, to], [w, to], [w, r], [0.1, r], [0.1, 26.3], [2.9, 24.0]],
    ];
    let party = PARTY - edge;
    let lower = [
        vec![
            [0.1, 0.1],
            [3.1, 0.1],
            [3.1, edge],
            [5.3, edge],
            [5.3, 0.1],
            [party, 0.1],
            [party, v0],
            [0.1, v0],
        ],
        rect(u1, v0, party, HALL[1]),
        rect(u0, v1, u1, HALL[1]),
        vec![
            [0.1, v0],
            [u0, v0],
            [u0, HALL[1]],
            [2.9, HALL[1]],
            [2.9, 21.9],
            [0.1, 19.6],
        ],
    ];
    upper
        .into_iter()
        .map(|plan| (FIRST, DEEP, plan))
        .chain([(FIRST, THIN, rect(TURN[1], near, w, middle))])
        .chain(lower.into_iter().map(|plan| (EASTERN, THIN, plan)))
        .collect()
}
