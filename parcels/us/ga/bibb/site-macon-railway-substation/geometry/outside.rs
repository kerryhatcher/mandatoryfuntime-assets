//! The walls: brick piers with a corbelled head between them, windows under low arches, barred shutters on the south side,
//! and the two canopies.

use super::*;

/// The middle of the front door and of its canopy.
const DOOR: f32 = 0.4;
/// The door on the parking side.
const SIDE_DOOR: f32 = 23.6;
const DARK: Ink = C(0x1b1d1e);
const CLOTH: Ink = C(0x2c343b);

fn posts() -> impl Iterator<Item = ([f32; 2], [f32; 2])> {
    [-0.85, 1.65]
        .map(|u| ([u, -2.15], [2.2, 5.6]))
        .into_iter()
        .chain([22.2, 25.1].map(|v| ([14.2, v], [-1.6, 2.3])))
        .chain([37.53, 39.2].map(|v| ([10.37, v], [-1.6, 6.8])))
}

pub fn draw(s: &mut Scene) {
    front(s);
    north(s);
    south(s);
    back(s);
    fire_stair(s);
    for ([u, v], y) in posts() {
        SITE.cuboid(s, DARK, [u - 0.03, u + 0.03], y, [v - 0.03, v + 0.03]);
    }
}

/// The piers of a wall, and between them the corbelled head of each panel.
fn piers(s: &mut Scene, f: Face, piers: &[[f32; 2]]) {
    for &p in piers {
        slab(s, BRICK, f, p, [FOOT, HEAD + 0.3], [0.0, 0.12]);
    }
    for w in piers.windows(2) {
        let line = [w[0][1], w[1][0]];
        slab(s, BRICK, f, line, [HEAD - 0.12, HEAD], [0.0, 0.04]);
        slab(s, BRICK, f, line, [HEAD, HEAD + 0.12], [0.0, 0.08]);
        slab(s, BRICK, f, line, [HEAD + 0.12, HEAD + 0.3], [0.0, 0.12]);
    }
}

/// Two rows of bricks in a low arch over an opening, with the space under it painted.
fn low_arch(s: &mut Scene, f: Face, [u, half]: [f32; 2], y: f32, fill: Ink) {
    let (inner, outer) = (arch(u, half, y, 0.17, 8), arch(u, half + 0.22, y, 0.42, 8));
    poly(s, fill, f, &inner, 0.03);
    band(s, BRICK, f, &inner, &outer, [0.0, 0.06]);
}

/// What is round a window in the brick: the sill, and the arch over its head.
fn glazed(s: &mut Scene, f: Face, [u, half]: [f32; 2], y: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [y[1], y[1] + 0.09],
        [0.0, 0.03],
    );
    slab(
        s,
        M(Mat::Concrete),
        f,
        [u - half - 0.12, u + half + 0.12],
        [y[0] - 0.13, y[0]],
        [0.0, 0.1],
    );
    low_arch(s, f, [u, half + 0.08], y[1] + 0.09, WHITE);
}

/// A pair of board shutters with strap hinges, closed.
fn shutters(s: &mut Scene, f: Face, [u, half]: [f32; 2], [foot, top]: [f32; 2]) {
    slab(s, PAINT.shutter, f, [u - half, u + half], [foot, top], [0.0, 0.05]);
    low_arch(s, f, [u, half], top, PAINT.shutter);
    let boards = (half * 2.0 / 0.18) as usize;
    for i in 1..boards {
        let x = u - half + half * 2.0 * i as f32 / boards as f32;
        slab(
            s,
            DARK,
            f,
            [x - 0.007, x + 0.007],
            [foot + 0.03, top - 0.03],
            [0.05, 0.056],
        );
    }
    for y in [foot + (top - foot) * 0.18, foot + (top - foot) * 0.82] {
        for x in [[u - half + 0.03, u - 0.08], [u + 0.08, u + half - 0.03]] {
            slab(s, DARK, f, x, [y - 0.035, y + 0.035], [0.05, 0.075]);
        }
    }
    slab(
        s,
        M(Mat::Concrete),
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot - 0.13, foot],
        [0.0, 0.1],
    );
}

fn front(s: &mut Scene) {
    let f = SITE.facing(FRONT[1]);
    piers(
        s,
        f,
        &[
            [-8.2, -7.65],
            [-4.3, -3.75],
            [-1.8, -1.3],
            [2.1, 2.6],
            [4.6, 5.1],
            [8.35, 8.9],
        ],
    );
    for (u, half) in [(-5.95, 0.72), (-2.78, 0.38), (3.55, 0.38), (6.72, 0.72)] {
        glazed(s, f, [u, half], [3.95, 6.6]);
        glazed(s, f, [u, half], [8.05, 9.45]);
    }
    glazed(s, f, [DOOR, 0.72], [8.05, 9.45]);
    // The doorway is an old wide one, with a smaller door in it between two barn doors.
    for u in [[DOOR - 1.3, DOOR - 0.54], [DOOR + 0.54, DOOR + 1.3]] {
        slab(s, DARK, f, u, [2.0, 5.13], [0.0, 0.03]);
    }
    slab(s, DARK, f, [DOOR - 1.3, DOOR + 1.3], [5.13, 5.3], [0.0, 0.03]);
    for u in [DOOR - 0.88, DOOR + 0.88] {
        slab(s, WHITE, f, [u - 0.34, u + 0.34], [2.9, 5.0], [0.03, 0.07]);
        for (a, b) in [([-0.3, 3.0], [0.3, 3.95]), ([0.3, 3.95], [-0.3, 4.9])] {
            bar(
                s,
                PAINT.shutter,
                f,
                [u + a[0], a[1]],
                [u + b[0], b[1]],
                0.07,
                [0.07, 0.09],
            );
        }
    }
    for u in [DOOR - 1.55, DOOR + 1.55] {
        lantern(s, f.p(u, 4.75, 0.24), 5.1);
    }
    canopy(s, f, [DOOR - 1.3, DOOR + 1.3], [5.5, 6.55, 0.4], 3.95);
}

/// A cloth canopy that stands out from the wall by `out`, with a round top and a scalloped edge. `y` is its foot, where
/// its top begins to curve, and how far that rises.
fn canopy(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: [f32; 3], out: f32) {
    let shape: Vec<_> = arch((a + b) / 2.0, (b - a) / 2.0, y[1], y[2], 8)
        .into_iter()
        .chain([[b, y[0]], [a, y[0]]])
        .collect();
    prism(s, CLOTH, f, &shape, [0.13, out]);
    for i in 0..8 {
        let u = a + (i as f32 + 0.5) * (b - a) / 8.0;
        disc(s, CLOTH, f, [u, y[0]], (b - a) / 17.0, out + 0.01);
    }
}

/// The parking side, where the ground is a storey lower.
fn north(s: &mut Scene) {
    let f = SITE.right(FRONT[2]);
    let [near, far] = [FRONT[1], REAR[3]];
    piers(
        s,
        f,
        &[
            [near, near + 0.5],
            [5.45, 5.9],
            [9.2, 9.65],
            [13.0, 13.45],
            [16.8, 17.25],
            [20.8, 21.3],
            [25.7, 26.2],
            [30.5, 31.0],
            [35.5, 36.0],
            [far - 0.5, far],
        ],
    );
    for (i, v) in [3.8, 7.55, 11.3, 15.1, 19.0, SIDE_DOOR, 28.3, 33.2]
        .into_iter()
        .enumerate()
    {
        glazed(s, f, [v, 0.68], [4.05, 6.55]);
        glazed(s, f, [v, 0.68], [8.25, 9.55]);
        match i {
            4 | 6 => glazed(s, f, [v, 0.68], [-0.1, 1.05]),
            1..=3 | 7 => shutters(s, f, [v, 0.72], [-0.1, 1.1]),
            _ => {}
        }
    }
    for v in [[SIDE_DOOR - 1.1, SIDE_DOOR - 0.78], [SIDE_DOOR + 0.78, SIDE_DOOR + 1.1]] {
        slab(s, WHITE, f, v, [-1.5, 1.38], [0.0, 0.04]);
    }
    slab(
        s,
        WHITE,
        f,
        [SIDE_DOOR - 1.1, SIDE_DOOR + 1.1],
        [1.38, 1.6],
        [0.0, 0.04],
    );
    canopy(s, f, [SIDE_DOOR - 1.65, SIDE_DOOR + 1.65], [2.2, 2.95, 0.4], 5.5);
    for y in [[-1.3, 1.0], [6.95, 9.0]] {
        slab(s, WHITE, f, [37.7, 38.8], [y[0], y[1] + 0.1], [0.0, 0.03]);
        slab(s, C(0x35393b), f, [37.8, 38.7], y, [0.03, 0.07]);
    }
    for v in [20.4, 21.55] {
        slab(s, C(0x5c5a55), f, [v - 0.05, v + 0.05], [-1.4, 11.0], [0.13, 0.23]);
    }
}

fn south(s: &mut Scene) {
    let f = SITE.left(FRONT[0]);
    let [near, far] = [FRONT[1], FRONT[3]];
    piers(
        s,
        f,
        &[
            [-far, -far + 0.45],
            [-12.35, -11.9],
            [-8.95, -8.5],
            [-5.55, -5.1],
            [-near - 0.5, -near],
        ],
    );
    for v in [3.8, 7.05, 10.45, 13.85] {
        shutters(s, f, [-v, 0.75], [4.25, 6.55]);
    }
    for v in [4.0, 9.2] {
        // Lamps on bent arms.
        bar(s, DARK, f, [-v, 10.3], [-v, 10.75], 0.04, [0.12, 0.16]);
        SITE.cuboid(
            s,
            DARK,
            [FRONT[0] - 0.95, FRONT[0] - 0.12],
            [10.71, 10.75],
            [v - 0.02, v + 0.02],
        );
        let at = SITE.at(FRONT[0] - 0.95, v);
        lathe(
            s,
            WHITE,
            [at.x, at.y],
            &[(10.42, 0.24), (10.55, 0.08), (10.72, 0.04)],
            10,
            0.0,
        );
    }
    let step = SITE.left(MIDDLE[0]);
    glazed(s, step, [-18.0, 0.68], [8.25, 9.55]);
    // The newer part, in pale boards.
    let [u0, v0, u1, v1] = ANNEX;
    for (f, line) in [
        (SITE.left(u0), [-v1, -v0]),
        (SITE.facing(v0), [u0, MIDDLE[0]]),
        (SITE.behind(v1), [-u1, -u0]),
    ] {
        clapboards(s, C(0x9d9788), f, line, [3.0, 9.0], 0.24);
    }
    let f = SITE.left(u0);
    slab(s, WHITE, f, [-23.6, -22.4], [4.0, 6.3], [0.0, 0.03]);
    leaf(
        s,
        f.moved(0.0, 0.0, 0.03),
        [-23.0, 0.48],
        [4.05, 6.2],
        [C(0x35393b), DARK],
    );
    let end = SITE.left(REAR[0]);
    shutters(s, end, [-38.0, 0.75], [5.4, 7.2]);
    slab(s, DARK, end, [-40.3, -39.2], [3.4, 4.4], [0.0, 0.03]);
}

fn back(s: &mut Scene) {
    let f = SITE.behind(REAR[3]);
    piers(s, f, &[[-8.9, -8.4], [-5.3, -4.85], [-1.65, -1.2], [1.8, 2.3]]);
    for u in [-6.85, -3.25, 0.3] {
        glazed(s, f, [u, 0.68], [8.1, 9.5]);
        shutters(s, f, [u, 0.72], [4.2, 6.6]);
    }
}

/// The iron stair from the upper door at the back of the parking side: down along the wall to a landing past the corner,
/// then round it to the higher ground behind.
fn fire_stair(s: &mut Scene) {
    let (iron, [u0, u1]) = (C(0x2a2c2d), [FRONT[2] + 0.13, 10.4]);
    let (high, turn, corner) = (6.88, 5.3, [41.5, 42.7]);
    SITE.cuboid(s, iron, [u0, u1], [high - 0.08, high], [37.5, 39.2]);
    SITE.cuboid(s, iron, [u0, u1], [turn - 0.08, turn], corner);
    for i in 1..8 {
        let (v, y) = (39.2 + i as f32 * 0.29, high - i as f32 * (high - turn) / 8.0);
        SITE.cuboid(s, iron, [u0 + 0.05, u1 - 0.05], [y - 0.04, y], [v - 0.28, v]);
    }
    for i in 1..10 {
        let (u, y) = (u0 - i as f32 * 0.17, turn - i as f32 * 0.2);
        SITE.cuboid(
            s,
            iron,
            [u, u + 0.2],
            [y - 0.04, y],
            [corner[0] + 0.2, corner[1] - 0.05],
        );
    }
    let side = SITE.right(u1);
    // The strings and the two rails of each part.
    for (up, wide) in [(-0.1, 0.18), (0.5, 0.04), (0.95, 0.05)] {
        for (a, b) in [
            ([37.5, high], [39.2, high]),
            ([39.2, high], [corner[0], turn]),
            ([corner[0], turn], [corner[1], turn]),
        ] {
            bar(s, iron, side, [a[0], a[1] + up], [b[0], b[1] + up], wide, [-0.04, 0.0]);
        }
        let behind = SITE.behind(corner[1]);
        for (a, b) in [([-u1, turn], [-u0, turn]), ([-u0, turn], [-u0 + 1.6, turn - 1.88])] {
            bar(
                s,
                iron,
                behind,
                [a[0], a[1] + up],
                [b[0], b[1] + up],
                wide,
                [-0.04, 0.0],
            );
        }
    }
    for (u, v, y) in [
        (u1 - 0.03, 37.53, [high, high + 0.95]),
        (u1 - 0.03, 39.2, [high, high + 0.95]),
        (u1 - 0.03, corner[0], [turn, turn + 0.95]),
        (u1 - 0.03, corner[1] - 0.03, [FOOT, turn + 0.95]),
        (u0, corner[1] - 0.03, [FOOT, turn + 0.95]),
    ] {
        SITE.cuboid(s, iron, [u - 0.03, u + 0.03], y, [v - 0.03, v + 0.03]);
    }
}
