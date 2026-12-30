//! The grounds: the bank to the avenue with its concrete steps, the walk between two magnolias, the red gravel court and the
//! building behind, the patio with its brick grill, and the trees. Places are `[u, v]` unless they are said to be on the map.

use super::*;
use crate::city::world::{
    furniture::{chair, table},
    parcel::vec2,
};
use outdoors::{from_line, shrub};

/// The lot, on the map.
pub const LOT: [[f32; 2]; 4] = [
    [-3179.0, 1130.7],
    [-3214.9, 1081.3],
    [-3252.6, 1108.4],
    [-3216.7, 1158.0],
];

/// The surveyed ground every five metres from here. Points under the houses are lower than the survey guessed.
const CORNER: Vec2 = Vec2::new(-3260.0, 1090.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 17]; 13] = [
    [50.05, 50.02, 50.03, 50.45, 51.95, 51.95, 52.13, 52.43, 52.62, 52.68, 52.93, 53.09, 53.04, 53.04, 54.17, 54.18, 54.44],
    [50.00, 49.98, 50.03, 51.01, 51.85, 51.99, 52.39, 52.57, 52.73, 52.80, 52.94, 53.08, 53.06, 53.97, 54.01, 54.40, 54.50],
    [49.97, 50.02, 51.07, 51.53, 52.18, 52.11, 52.42, 52.74, 52.84, 52.98, 52.95, 53.30, 53.33, 53.70, 53.95, 54.40, 54.50],
    [50.23, 51.01, 51.32, 51.82, 52.27, 52.36, 52.49, 52.90, 53.00, 53.14, 53.24, 53.33, 53.70, 53.76, 54.36, 54.47, 54.55],
    [50.65, 51.32, 51.72, 51.99, 52.24, 52.39, 52.56, 52.74, 52.98, 53.17, 53.22, 53.37, 54.00, 54.30, 54.37, 54.48, 54.52],
    [50.96, 51.12, 51.89, 51.96, 52.18, 52.58, 52.64, 52.85, 52.99, 53.10, 53.28, 53.90, 54.30, 54.23, 54.35, 54.42, 54.46],
    [50.85, 51.22, 51.75, 52.08, 52.26, 52.87, 52.81, 52.90, 53.06, 53.08, 53.10, 54.00, 54.25, 54.37, 54.40, 54.47, 54.39],
    [50.96, 51.27, 51.58, 51.95, 52.33, 52.81, 52.94, 53.00, 53.32, 53.51, 53.55, 54.23, 54.28, 54.38, 54.37, 54.44, 54.34],
    [51.37, 51.33, 51.56, 52.23, 52.47, 52.95, 53.00, 53.08, 53.35, 53.59, 53.84, 54.33, 54.38, 54.35, 54.39, 54.40, 54.37],
    [51.44, 51.58, 51.98, 52.32, 52.48, 52.60, 53.05, 53.09, 53.40, 53.70, 53.82, 54.24, 54.26, 54.21, 54.43, 53.08, 53.25],
    [51.43, 51.83, 52.09, 52.37, 52.67, 53.18, 53.14, 53.18, 53.37, 53.66, 53.98, 54.17, 54.23, 54.08, 53.07, 52.98, 53.13],
    [51.93, 51.95, 52.09, 52.38, 52.77, 52.88, 53.14, 53.29, 53.39, 53.87, 53.95, 54.14, 54.19, 53.68, 52.73, 52.98, 53.06],
    [52.00, 52.14, 52.25, 52.41, 52.94, 53.03, 53.13, 53.32, 53.66, 53.74, 54.03, 52.94, 52.87, 52.53, 52.80, 52.90, 52.85],
];

/// The height of a point of the ground grid, which is `natural` away from here. The avenue keeps its own.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if from_line(p, &AVENUE) < 9.6 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

/// The middle of Vineville Avenue, on the map.
const AVENUE: [Vec2; 3] = [vec2(-3250.0, 1195.4), vec2(-3203.9, 1161.7), vec2(-3137.6, 1108.3)];

/// The walk from the porch, and the head and the foot of the steps in the bank.
const WALK: [f32; 4] = [6.7, -11.2, 8.3, -1.5];
const DOWN: [f32; 2] = [-11.2, -13.4];
/// The strips of concrete by the avenue.
const SIDEWALK: [[f32; 2]; 4] = [[-21.0, -14.9], [27.0, -11.6], [27.0, -13.2], [-21.0, -16.4]];

/// The court of red gravel, and the way to the lane behind. Trees hide its end, so that is a guess.
const COURT: [[f32; 2]; 10] = [
    [-6.8, 25.6],
    [-1.0, 24.4],
    [7.0, 24.5],
    [16.9, 22.6],
    [16.9, 27.6],
    [8.0, 27.6],
    [3.6, 29.2],
    [1.0, 33.0],
    [-2.8, 35.8],
    [-7.4, 34.0],
];
const LANE: [[f32; 2]; 4] = [[-4.6, 33.0], [-5.0, 40.0], [-3.2, 47.0], [-1.0, 55.0]];
const PATIO: [f32; 4] = [15.5, 10.8, 20.2, 20.1];
const SIDE: [f32; 4] = [14.35, 15.9, 15.5, 22.1];
/// The building behind, and the lower part at its back.
const BARN: [f32; 4] = [17.0, 20.4, 23.8, 29.4];
const LEAN: [f32; 4] = [17.4, 29.4, 22.4, 34.0];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LOT.to_vec()), 1);
    // Leaves under the magnolias and the trees along both sides and at the back.
    for bed in [
        &[
            [-19.6, -11.0],
            [-0.6, -9.6],
            [-1.6, -3.0],
            [-5.6, 1.0],
            [-14.0, 11.0],
            [-20.4, 11.0],
        ][..],
        &[
            [9.4, -9.4],
            [26.8, -8.6],
            [26.2, 9.0],
            [16.4, 8.8],
            [16.4, -1.6],
            [9.4, -1.8],
        ],
        &[[-20.4, 11.0], [-8.6, 11.0], [-7.4, 34.0], [-4.0, 49.8], [-21.4, 49.2]],
        &[[1.4, 40.0], [14.0, 34.4], [25.2, 34.4], [24.8, 51.0], [2.0, 50.6]],
    ] {
        s.lay(tile, Mat::Mulch, &on_map(bed), 2);
    }
    for r in [
        [-1.6, 0.4, 0.5, 4.3],
        [-1.4, 6.7, 0.6, 9.6],
        [14.5, 2.8, 15.8, 4.4],
        [14.5, 6.7, 15.8, 9.6],
        [20.2, 14.6, 25.4, 19.8],
    ] {
        s.lay(tile, Mat::Mulch, &area(r), 3);
    }
    s.lay_path(tile, Mat::Dirt, &LANE.map(|[u, v]| at(u, v)), 3.0, 4);
    // Laid in parts that have no hollow corners.
    for part in [
        &COURT[3..6],
        &[COURT[0], COURT[1], COURT[2], COURT[3], COURT[5], COURT[6], COURT[9]][..],
        &[COURT[6], COURT[7], COURT[8], COURT[9]],
    ] {
        s.lay(tile, Mat::Dirt, &on_map(part), 4);
    }
    s.lay(tile, Mat::Slate, &area(PATIO), 4);
    for r in [SIDE, WALK] {
        s.lay(tile, Mat::Concrete, &area(r), 5);
    }
    s.lay(tile, Mat::Concrete, &on_map(&SIDEWALK), 3);
}

/// Shrubs: place, size and leaves.
const SHRUBS: [([f32; 2], f32, Mat); 17] = [
    ([-1.0, 1.4], 0.95, Mat::DarkLeaf),
    ([-0.9, 3.3], 0.85, Mat::DarkLeaf),
    ([-0.6, 7.7], 0.6, Mat::FreshLeaf),
    ([-0.4, 9.2], 0.7, Mat::DarkLeaf),
    ([0.6, 13.6], 0.7, Mat::DarkLeaf),
    ([1.4, 19.4], 0.9, Mat::DarkLeaf),
    ([15.6, 3.4], 0.6, Mat::DarkLeaf),
    ([15.6, 7.7], 0.6, Mat::DarkLeaf),
    ([15.4, 9.2], 0.55, Mat::FreshLeaf),
    ([21.3, 15.4], 0.9, Mat::DarkLeaf),
    ([23.0, 16.2], 1.1, Mat::DarkLeaf),
    ([24.4, 18.0], 1.0, Mat::FreshLeaf),
    ([22.6, 18.8], 0.8, Mat::DarkLeaf),
    ([25.0, 6.8], 1.0, Mat::DarkLeaf),
    ([25.3, 3.4], 1.1, Mat::DarkLeaf),
    ([25.6, -3.0], 1.1, Mat::DarkLeaf),
    ([25.9, -7.0], 1.0, Mat::DarkLeaf),
];

/// The brick grill: a hearth in a corner of low walls.
const GRILL: [([f32; 4], f32); 3] = [
    ([18.1, 15.6, 18.5, 18.0], 0.95),
    ([18.5, 17.6, 20.0, 18.0], 0.95),
    ([18.5, 16.9, 19.3, 17.6], 0.7),
];

/// The patio's table.
const TABLE: [f32; 2] = [17.6, 12.7];

pub fn build(m: &mut Model) {
    let middle = (WALK[0] + WALK[2]) / 2.0;
    let (head, foot) = (at(middle, DOWN[0]), at(middle, DOWN[1]));
    outdoors::steps(
        m,
        foot,
        head,
        WALK[2] - WALK[0],
        [map::ground(foot) + 0.02, map::ground(head) + 0.03],
        Mat::Concrete,
    );
    // Brick steps to the porch.
    let (foot, head) = (at(middle, -1.66), at(middle, -1.15));
    outdoors::steps(
        m,
        foot,
        head,
        2.3,
        [map::ground(foot) + 0.02, PORCH - 0.01],
        Mat::RedBrick,
    );
    for (r, high) in GRILL {
        let y = map::ground(at(r[0], r[1]));
        m.show(Mat::RedBrick, area(r), y - 0.3, y + high);
    }
    let p = at(TABLE[0], TABLE[1]);
    let y = map::ground(p) + 0.03;
    table(
        m,
        p,
        at(1.0, 0.0) - at(0.0, 0.0),
        Vec2::splat(0.9),
        y,
        Mat::PaleBlue,
        Mat::Metal,
    );
    for (du, dv) in [(-0.95, 0.0), (0.95, 0.0), (0.0, -0.95), (0.0, 0.95)] {
        let q = at(TABLE[0] + du, TABLE[1] + dv);
        chair(m, q, (p - q).normalize(), map::ground(q) + 0.03, Mat::Trim, Mat::Metal);
    }
}

pub fn draw(s: &mut Scene) {
    for ([u, v], size, leaf) in SHRUBS {
        shrub(s, at(u, v), size, leaf);
    }
    // Slanting cheeks of concrete beside the steps in the bank.
    let ground = |u: f32, v: f32| map::ground(at(u, v));
    for u in [WALK[0] - 0.14, WALK[2] + 0.14] {
        beam(
            s,
            M(Mat::Concrete),
            SITE.p3(u, ground(7.5, DOWN[1]) + 0.05, DOWN[1] - 0.1),
            SITE.p3(u, ground(7.5, DOWN[0]) + 0.1, DOWN[0] + 0.1),
            [0.26, 0.3],
        );
    }
    // The grill's grate and its ledge of flat bricks.
    let y = ground(18.1, 15.6);
    cube_on(s, BLACK, [18.55, 16.95, 19.25, 17.55], [y + 0.7, y + 0.72]);
    for [u0, v0, u1, v1] in [[18.06, 15.56, 18.54, 18.04], [18.54, 17.56, 20.04, 18.04]] {
        cube_on(s, C(0x8f4a38), [u0, v0, u1, v1], [y + 0.95, y + 1.0]);
    }
    barn(s);
}

/// The building behind. Its walls and doors are a guess: only the roof is seen from above.
fn barn(s: &mut Scene) {
    let [u0, v0, u1, v1] = BARN;
    cube_on(s, SIDING, BARN, [FOOT, 58.35]);
    for (f, turn) in [(SITE.facing(v0), 1.0f32), (SITE.behind(v1), -1.0)] {
        poly(
            s,
            SIDING,
            f,
            &[[turn * u0, 58.35], [turn * u1, 58.35], [turn * 20.4, 59.93]],
            0.0,
        );
        slab(
            s,
            C(0x25282a),
            f,
            [turn * 20.4 - 0.25, turn * 20.4 + 0.25],
            [58.7, 59.2],
            [0.0, 0.03],
        );
    }
    let ground = map::ground(at(u0 - 0.4, 25.0));
    let west = SITE.left(u0);
    let mut y = ground + 0.2;
    while y < 58.3 {
        for (f, [a, b]) in [
            (SITE.facing(v0), [u0, u1]),
            (west, [-v1, -v0]),
            (SITE.right(u1), [v0, v1]),
            (SITE.behind(v1), [-u1, -u0]),
        ] {
            slab(s, LINE, f, [a, b], [y, y + 0.014], [-0.01, 0.006]);
        }
        y += 0.16;
    }
    // Two wide doors to the court, and a loft's windows over them.
    for v in [23.0f32, 26.6] {
        slab(
            s,
            WHITE,
            west,
            [-v - 1.45, -v + 1.45],
            [ground - 0.2, ground + 2.5],
            [0.0, 0.03],
        );
        slab(
            s,
            C(0xc9cbc6),
            west,
            [-v - 1.32, -v + 1.32],
            [ground - 0.2, ground + 2.36],
            [0.0, 0.045],
        );
        for i in 1..4 {
            slab(
                s,
                C(0x9ea19d),
                west,
                [-v - 1.32, -v + 1.32],
                [ground + 0.59 * i as f32 - 0.01, ground + 0.59 * i as f32 + 0.01],
                [0.03, 0.053],
            );
        }
        slab(
            s,
            WHITE,
            west,
            [-v - 0.5, -v + 0.5],
            [ground + 3.2, ground + 4.35],
            [0.0, 0.04],
        );
        slab(
            s,
            C(0x2b373d),
            west,
            [-v - 0.42, -v + 0.42],
            [ground + 3.28, ground + 4.27],
            [0.0, 0.055],
        );
        for (u, y) in [
            ([-v - 0.42, -v + 0.42], [ground + 3.76, ground + 3.79]),
            ([-v - 0.015, -v + 0.015], [ground + 3.28, ground + 4.27]),
        ] {
            slab(s, WHITE, west, u, y, [0.05, 0.068]);
        }
    }
    let front = SITE.facing(v0);
    slab(s, WHITE, front, [19.9, 21.0], [53.6, 56.45], [0.0, 0.03]);
    slab(s, SHUTTER, front, [20.0, 20.9], [53.6, 56.35], [0.0, 0.045]);
    cube_on(s, C(0xcfcfc8), LEAN, [FOOT, 55.75]);
    let [a, b, c, d] = LEAN;
    cube_on(s, C(0x55595b), [a - 0.2, b, c + 0.2, d + 0.25], [55.75, 55.9]);
}
