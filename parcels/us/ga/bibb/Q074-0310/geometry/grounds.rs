//! What stands round the house: the wall and rails over the drop in the east, the iron fence in the west, and the meters.

use super::*;
use crate::city::world::{outdoors, yard};

/// The wall of blocks at the drop, with iron rails on it, and the guard rail from there to the street.
const EDGE: [[f32; 2]; 2] = [[9.62, 10.4], [9.56, -1.75]];
const GUARD: [[f32; 2]; 2] = [[9.4, -2.0], [8.7, -5.8]];
const TOP: f32 = 30.8;
const RAIL: f32 = 31.8;
/// The iron fence to the house next door.
const FENCE: [[f32; 2]; 2] = [[-0.06, -1.35], [-3.8, -0.15]];

fn on_map(line: [[f32; 2]; 2]) -> [Vec2; 2] {
    line.map(|[u, v]| SITE.at(u, v))
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let (f, half) = site.between(EDGE[0], EDGE[1]);
    slab(s, C(0xa7a49b), f, [-half, half], [FOOT, TOP], [-0.1, 0.1]);
    slab(s, C(0xbab7ad), f, [-half, half], [TOP, TOP + 0.05], [-0.13, 0.13]);
    let iron = C(0x1f2022);
    for y in [TOP + 0.15, RAIL - 0.04] {
        slab(s, iron, f, [-half, half], [y - 0.02, y + 0.02], [-0.02, 0.02]);
    }
    let count = (half * 2.0 / 0.14) as usize;
    for i in 0..=count {
        let u = -half + 2.0 * half * i as f32 / count as f32;
        let thick = if i % 16 == 0 { 0.035 } else { 0.011 };
        slab(
            s,
            iron,
            f,
            [u - thick, u + thick],
            [TOP + 0.05, RAIL - if i % 16 == 0 { -0.03 } else { 0.06 }],
            [-thick, thick],
        );
    }
    yard::guard_rail(s, &on_map(GUARD));
    outdoors::fence(s, &on_map(FENCE), 1.75, (0.13, 0.02), Mat::Charcoal);
    // The meter with its pipe, and the box under it, right of the window.
    let f = site.facing(0.0);
    let grey = C(0x9fa3a3);
    slab(s, grey, f, [8.42, 8.68], [FLOOR + 1.45, FLOOR + 1.8], [0.012, 0.12]);
    slab(s, grey, f, [8.52, 8.57], [FLOOR + 1.8, HEAD - 0.3], [0.012, 0.06]);
    slab(s, grey, f, [8.38, 8.7], [FLOOR + 0.55, FLOOR + 1.12], [0.066, 0.17]);
    slab(s, grey, f, [8.52, 8.57], [FLOOR + 1.12, FLOOR + 1.45], [0.066, 0.1]);
}
