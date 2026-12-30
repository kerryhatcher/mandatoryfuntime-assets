//! What stands out from the walls of the school of 1930: cast stone at the piers, bands, the battlements, the towers' tracery, the
//! arches of the three entrances, the bars of the steel windows and the chimney.

use super::{school::*, *};

/// A pier of brick between toothed blocks of stone, from the base to the head with its tracery.
fn pier(s: &mut Scene, f: Face, u: f32, wide: f32, [low, high]: [f32; 2], out: f32) {
    let h = wide / 2.0;
    slab(s, BRICK, f, [u - h, u + h], [low, high - 1.9], [-0.05, out]);
    // The blocks go in and out along the brick.
    let (mut y, mut long) = (low, true);
    while y < high - 1.95 {
        let top = (y + 0.36).min(high - 1.9);
        let deep = if long { 0.36 } else { 0.22 } * wide;
        for [a, b] in [[u - h, u - h + deep], [u + h - deep, u + h]] {
            slab(
                s,
                STONE,
                f,
                [a - 0.004, b + 0.004],
                [y + 0.004, top - 0.004],
                [-0.04, out + 0.016],
            );
        }
        y = top;
        long = !long;
    }
    for y in [low, FLOORS[2] - 0.5] {
        slab(
            s,
            STONE,
            f,
            [u - h - 0.01, u + h + 0.01],
            [y, y + 0.42],
            [-0.04, out + 0.024],
        );
        slab(
            s,
            WORN,
            f,
            [u - h - 0.05, u + h + 0.05],
            [y + 0.42, y + 0.52],
            [-0.04, out + 0.06],
        );
    }
    crest(s, f, u, wide, high, out);
}

/// The head of a pier: a panel of tracery under a low arch.
fn crest(s: &mut Scene, f: Face, u: f32, wide: f32, high: f32, out: f32) {
    let h = wide / 2.0;
    slab(
        s,
        WORN,
        f,
        [u - h - 0.06, u + h + 0.06],
        [high - 1.92, high - 1.8],
        [-0.4, out + 0.07],
    );
    let body = arch(u, h + 0.02, high - 0.22, 0.2, 8);
    let mut shape = vec![[u - h - 0.02, high - 1.8], [u + h + 0.02, high - 1.8]];
    shape.extend(right_to_left(body));
    prism(s, STONE, f, &shape, [-0.45, out + 0.02]);
    let (w, d) = (h * 0.66, out + 0.03);
    slab(s, WORN, f, [u - w, u + w], [high - 1.62, high - 0.42], [out, d]);
    for (x, y, r) in [(-0.5, 0.62, 0.3), (0.5, 0.62, 0.3), (0.0, 0.9, 0.3), (0.0, 1.32, 0.42)] {
        ring(s, STONE, f, [u + x * w, high - y], r * w, r * w + 0.05, [out, d + 0.02]);
    }
    let cap = arch(u, h + 0.06, high - 0.2, 0.22, 8);
    for p in cap.windows(2) {
        bar(s, WORN, f, p[0], p[1], 0.09, [-0.46, out + 0.06]);
    }
}

/// An arch's line from its right end to its left one.
pub fn right_to_left(mut line: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    if line.first().map(|p| p[0]) < line.last().map(|p| p[0]) {
        line.reverse();
    }
    line
}

/// The faces of the main block, each with how long it is and its piers: their middle, their width and their height.
fn piers() -> Vec<(Face, Vec<(f32, f32)>)> {
    let half = [(1.1, 2.1), (10.25, 1.8), (19.7, 1.7)];
    let both: Vec<_> = half
        .iter()
        .copied()
        .chain(half.iter().map(|&(u, w)| (LONG - u, w)))
        .collect();
    let back: Vec<_> = [(1.1, 2.1), (10.1, 1.6), (LONG - 1.1, 2.1), (LONG - 10.1, 1.6)]
        .into_iter()
        .map(|(u, w)| (-u, w))
        .collect();
    let ends = [(1.05, 1.9), (7.2, 1.6), (12.15, 1.6), (DEEP - 1.05, 1.9)];
    vec![
        (SITE.facing(0.0), both),
        (SITE.behind(DEEP), back),
        (SITE.right(LONG), ends.to_vec()),
        (SITE.left(0.0), ends.map(|(v, w)| (-v, w)).to_vec()),
    ]
}

/// The middles of the piers along the wing behind.
const WING_PIERS: [f32; 6] = [24.5, 29.55, 34.65, 39.75, 44.9, HALL[3] - 0.6];

const BASE: f32 = FLOORS[1] - 0.12;

pub fn draw(s: &mut Scene) {
    for (f, places) in piers() {
        for (u, wide) in places {
            pier(s, f, u, wide, [BASE + 0.12, 61.7], 0.16);
            slab(
                s,
                PALE,
                f,
                [u - wide / 2.0, u + wide / 2.0],
                [45.6, BASE],
                [-0.05, 0.16],
            );
            slab(
                s,
                WORN,
                f,
                [u - wide / 2.0 - 0.06, u + wide / 2.0 + 0.06],
                [BASE, BASE + 0.12],
                [-0.05, 0.24],
            );
        }
    }
    bands(s);
    tower(s);
    ends(s);
    wing(s);
    way_in(s);
    bars(s);
    // The chimney at the back.
    let [u0, v0, u1, v1] = [18.75, DEEP, 20.85, DEEP + 2.0];
    cube_on(s, &SITE, BRICK, [u0, v0 + 0.01, u1, v1], [45.6, 63.4]);
    cube_on(
        s,
        &SITE,
        WORN,
        [u0 - 0.07, v0 - 0.06, u1 + 0.07, v1 + 0.07],
        [63.4, 63.6],
    );
    cube_on(s, &SITE, BLACK, [u0 + 0.4, v0 + 0.4, u1 - 0.4, v1 - 0.4], [63.6, 63.62]);
}

/// The walls between corners, on the outside: face, from and to.
fn stretches() -> Vec<(Face, [f32; 2])> {
    vec![
        (SITE.facing(0.0), [0.0, TOWER[0]]),
        (SITE.facing(0.0), [TOWER[2], LONG]),
        (SITE.behind(DEEP), [-LONG, -HALL[2]]),
        (SITE.behind(DEEP), [-HALL[0], 0.0]),
        (SITE.right(LONG), [0.0, DEEP]),
        (SITE.left(0.0), [-DEEP, 0.0]),
        (SITE.right(HALL[2]), [DEEP, HALL[3]]),
        (SITE.left(HALL[0]), [-HALL[3], -DEEP]),
        (SITE.behind(HALL[3]), [-HALL[2], -HALL[0]]),
    ]
}

fn bands(s: &mut Scene) {
    for (i, (f, [a, b])) in stretches().into_iter().enumerate() {
        let end = matches!(i, 4 | 5);
        let cuts: &[[f32; 2]] = if end {
            if i == 4 { &[[8.0, 11.35]] } else { &[[-11.35, -8.0]] }
        } else {
            &[]
        };
        let clear = runs::spans([a, b], cuts.iter().copied());
        for [a, b] in clear {
            slab(s, WORN, f, [a, b], [BASE, BASE + 0.12], [-0.03, 0.09]);
        }
        // Stone over the first windows and over the second ones, and the coping with its gaps.
        if i < 4 {
            slab(s, STONE, f, [a, b], [54.0, 54.36], [-0.03, 0.03]);
        }
        slab(s, STONE, f, [a, b], [58.66, 59.0], [-0.03, 0.03]);
        let count = ((b - a) / 3.3).round().max(1.0);
        let each = (b - a) / count;
        for k in 0..count as usize {
            let u = a + each * k as f32;
            slab(
                s,
                WORN,
                f,
                [u + 0.12, u + each - 0.12],
                [PARAPET, PARAPET + 0.1],
                [-0.5, 0.05],
            );
        }
        slab(s, BRICK, f, [a, b], [ROOF, PARAPET], [-0.46, -0.44]);
    }
}

/// The tower over the front door: four turrets, stone bars between the windows, tracery under the battlements, and finials.
fn tower(s: &mut Scene) {
    let [u0, v0, u1, v1] = TOWER;
    let (f, l, r, b) = (SITE.facing(v0), SITE.left(u0), SITE.right(u1), SITE.behind(v1));
    for (k, (f, places)) in [
        (f, [u0 + 1.0, u1 - 1.0]),
        (l, [-v0 - 1.0, -v1 + 1.0]),
        (r, [v0 + 1.0, v1 - 1.0]),
        (b, [-u1 + 1.0, -u0 - 1.0]),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, u) in places.into_iter().enumerate() {
            let near = matches!((i, u), (_, _)) && (u - places[0]).abs() < 0.01;
            let from_ground = f.at == SITE.facing(v0).at || (near && f.at == l.at) || (near && f.at == r.at);
            pier(
                s,
                f,
                u,
                2.0,
                [
                    if from_ground {
                        BASE + 0.12
                    } else {
                        PARAPET - 0.13 - 0.012 * k as f32
                    },
                    67.0,
                ],
                0.16,
            );
            if from_ground {
                slab(s, PALE, f, [u - 1.0, u + 1.0], [45.6, BASE + 0.12], [-0.05, 0.16]);
            }
        }
        let [a, b] = [places[0] + 1.0, places[1] - 1.0];
        slab(s, STONE, f, [a, b], [64.0, CROWN], [-0.02, 0.05]);
        slab(s, WORN, f, [a, b], [CROWN, CROWN + 0.14], [-0.5, 0.12]);
        slab(s, WORN, f, [a, b], [63.9, 64.02], [-0.02, 0.1]);
        let count = ((b - a) / 0.85).round() as usize;
        let each = (b - a) / count as f32;
        for i in 0..count {
            let u = a + each * (i as f32 + 0.5);
            slab(
                s,
                WORN,
                f,
                [u - each * 0.32, u + each * 0.32],
                [64.25, 65.1],
                [0.04, 0.062],
            );
            ring(s, WORN, f, [u, 65.45], 0.14, 0.2, [0.04, 0.075]);
        }
        for i in 0..=2 {
            let at = f.p(a + (b - a) * (0.2 + 0.3 * i as f32), CROWN + 0.14, -0.2);
            pinnacle(s, STONE, at, 0.13, 0.75);
        }
    }
    // The way up the middle: bars of stone, a brick panel with the name, and one over the arch.
    for u in [31.55, 33.15, 36.15, 37.75] {
        slab(s, STONE, f, [u - 0.15, u + 0.15], [54.6, 64.0], [-0.05, 0.12]);
    }
    slab(s, STONE, f, [31.7, 37.6], [54.55, 55.72], [-0.02, 0.04]);
    slab(s, STONE, f, [33.4, 35.9], [58.52, 59.36], [-0.02, 0.06]);
    let flat = |a: f32, b: f32| slab_line(a, b);
    for [a, b] in flat(31.7, 37.6) {
        slab(s, WORN, f, [a, b], [60.5, 60.62], [-0.02, 0.09]);
    }
}

fn slab_line(a: f32, b: f32) -> [[f32; 2]; 1] {
    [[a, b]]
}

/// A round-headed doorway of stone under a moulding, with a square of tracery over it.
pub fn portal(s: &mut Scene, f: Face, u: f32, half: f32, [foot, spring]: [f32; 2], rise: f32, wide: f32) {
    for x in [[u - half - wide, u - half], [u + half, u + half + wide]] {
        slab(s, STONE, f, x, [foot, spring], [-0.05, 0.2]);
        let mut y = foot + 0.42;
        while y < spring - 0.1 {
            slab(s, WORN, f, x, [y, y + 0.012], [-0.05, 0.204]);
            y += 0.42;
        }
    }
    band(
        s,
        STONE,
        f,
        &arch(u, half, spring, rise, 14),
        &arch(u, half + wide, spring, rise + wide, 14),
        [-0.05, 0.2],
    );
    band(
        s,
        WORN,
        f,
        &arch(u, half + wide, spring, rise + wide, 14),
        &arch(u, half + wide + 0.14, spring, rise + wide + 0.14, 14),
        [-0.05, 0.3],
    );
}

pub fn emblem(s: &mut Scene, f: Face, u: f32, y: f32, half: f32) {
    slab(s, STONE, f, [u - half, u + half], [y - half, y + half], [-0.02, 0.08]);
    slab(
        s,
        WORN,
        f,
        [u - half * 0.84, u + half * 0.84],
        [y - half * 0.84, y + half * 0.84],
        [0.0, 0.092],
    );
    ring(s, STONE, f, [u, y], half * 0.7, half * 0.82, [0.0, 0.125]);
    for i in 0..3 {
        let t = i as f32 * std::f32::consts::TAU / 3.0 + 0.5;
        let p = |r: f32, a: f32| [u + r * half * a.cos(), y + r * half * a.sin()];
        bar(s, STONE, f, p(0.0, 0.0), p(0.42, t), 0.05, [0.0, 0.12]);
        bar(s, STONE, f, p(0.42, t), p(0.72, t + 0.75), 0.05, [0.0, 0.12]);
    }
}

/// The two ends: a doorway, the tall window over it, blind panels at both sides, and a shield under a step of the parapet.
fn ends(s: &mut Scene) {
    for (f, turn, y) in [(SITE.left(0.0), -1.0, TERRACE[0]), (SITE.right(LONG), 1.0, TERRACE[1])] {
        let c = 9.68 * turn;
        portal(s, f, c, 0.98, [y, ENTRY + 2.36], 0.62, 0.36);
        slab(
            s,
            C(0x9d8f78),
            f,
            [c - 0.98, c + 0.98],
            [ENTRY + 2.31, ENTRY + 2.9],
            [-0.05, 0.02],
        );
        emblem(s, f, c, 52.6, 0.62);
        shield(s, f, c, 60.2);
        slab(s, BRICK, f, [c - 1.5, c + 1.5], [PARAPET - 0.02, 61.3], [-0.45, 0.004]);
        slab(s, WORN, f, [c - 1.58, c + 1.58], [61.3, 61.4], [-0.5, 0.06]);
        for v in [4.1, DEEP - 4.1] {
            let u = v * turn;
            let mut shape = vec![[u - 0.95, 51.9], [u + 0.95, 51.9]];
            shape.extend(right_to_left(arch(u, 0.95, 57.3, 0.45, 10)));
            prism(s, C(0xb9a98a), f, &shape, [-0.02, 0.012]);
            band(
                s,
                C(0x7d3a2c),
                f,
                &arch(u, 0.95, 57.3, 0.45, 10),
                &arch(u, 1.2, 57.3, 0.7, 10),
                [-0.02, 0.022],
            );
            slab(s, WORN, f, [u - 1.05, u + 1.05], [51.76, 51.9], [-0.02, 0.08]);
        }
        for side in [-1.0f32, 1.0] {
            lantern(s, f, c + side * 2.45, 51.0);
        }
    }
}

pub fn shield(s: &mut Scene, f: Face, u: f32, y: f32) {
    poly(
        s,
        STONE,
        f,
        &[
            [u - 0.36, y + 0.45],
            [u - 0.36, y - 0.2],
            [u, y - 0.55],
            [u + 0.36, y - 0.2],
            [u + 0.36, y + 0.45],
        ],
        0.05,
    );
    slab(s, WORN, f, [u - 0.24, u - 0.012], [y - 0.05, y + 0.2], [0.04, 0.075]);
    slab(s, WORN, f, [u + 0.012, u + 0.24], [y - 0.05, y + 0.2], [0.04, 0.075]);
}

/// An iron lantern on a bracket.
fn lantern(s: &mut Scene, f: Face, u: f32, y: f32) {
    slab(s, BLACK, f, [u - 0.02, u + 0.02], [y + 0.62, y + 0.66], [0.1, 0.42]);
    slab(s, BLACK, f, [u - 0.1, u + 0.1], [y + 0.55, y + 0.6], [0.24, 0.44]);
    slab(
        s,
        M(Mat::LitGlass),
        f,
        [u - 0.07, u + 0.07],
        [y + 0.12, y + 0.55],
        [0.27, 0.41],
    );
    slab(s, BLACK, f, [u - 0.1, u + 0.1], [y + 0.06, y + 0.12], [0.24, 0.44]);
}

/// The wing behind: flat piers, blind panels over the windows, and an iron pipe at each.
fn wing(s: &mut Scene) {
    let [a, _, c, d] = HALL;
    for (f, turn) in [(SITE.right(c), 1.0), (SITE.left(a), -1.0)] {
        for v in WING_PIERS {
            let u = v * turn;
            slab(s, BRICK, f, [u - 0.6, u + 0.6], [BASE + 0.12, 60.0], [-0.02, 0.12]);
            slab(s, WORN, f, [u - 0.64, u + 0.64], [60.0, 60.12], [-0.02, 0.17]);
            slab(s, PALE, f, [u - 0.6, u + 0.6], [45.6, BASE], [-0.02, 0.12]);
        }
        for v in PANELS {
            blind(s, f, v * turn);
        }
    }
    let f = SITE.behind(d);
    for u in [29.4, 34.65, 39.9] {
        slab(s, C(0xb9a98a), f, [-u - 0.95, -u + 0.95], [56.4, 58.3], [-0.02, 0.012]);
        head(s, f, -u, FLOORS[1] + 4.65);
    }
    for u in [27.1, 32.0, 37.3, 42.2] {
        slab(s, BRICK, f, [-u - 0.55, -u + 0.55], [BASE + 0.12, 60.0], [-0.02, 0.12]);
        slab(s, WORN, f, [-u - 0.6, -u + 0.6], [60.0, 60.12], [-0.02, 0.17]);
    }
}

/// Bricks on end over the round head of a window: the head itself is a stone-coloured panel over the square glass.
fn head(s: &mut Scene, f: Face, u: f32, y: f32) {
    band(
        s,
        C(0x7d3a2c),
        f,
        &arch(u, 0.95, y, 0.32, 10),
        &arch(u, 1.2, y, 0.56, 10),
        [-0.02, 0.03],
    );
    let mut shape = vec![[u - 0.95, y - 0.01], [u + 0.95, y - 0.01]];
    shape.extend(right_to_left(arch(u, 0.95, y, 0.32, 10)));
    prism(s, C(0x5a6a70), f, &shape, [-0.02, 0.012]);
}

fn blind(s: &mut Scene, f: Face, u: f32) {
    slab(s, C(0xb9a98a), f, [u - 0.95, u + 0.95], [56.0, 57.9], [-0.02, 0.012]);
    slab(s, WORN, f, [u - 1.02, u + 1.02], [55.88, 56.0], [-0.02, 0.06]);
    head(s, f, u, FLOORS[1] + 4.3);
}

/// The great arch, its vault, the blocks beside the steps and the lanterns.
fn way_in(s: &mut Scene) {
    let [_, v0, ..] = TOWER;
    let f = SITE.facing(v0);
    let (c, half, y) = (34.65, 2.735, FLOORS[1]);
    portal(s, f, c, half, [y, y + 2.45], 0.88, 0.52);
    // What is over the round head inside the square opening.
    let line = arch(c, half, y + 2.45, 0.88, 14);
    let mut left = vec![[c - half, y + 3.4], [c - half, y + 2.45]];
    let mut right = vec![[c + half, y + 2.45], [c + half, y + 3.4]];
    let mut round = right_to_left(line);
    round.reverse();
    let middle = round.len() / 2;
    left.extend(round[1..=middle].iter().copied());
    left.push([c, y + 3.4]);
    right.push([c, y + 3.4]);
    right.extend(round[middle..round.len() - 1].iter().copied());
    for shape in [left, right] {
        for w in 1..shape.len() - 1 {
            prism(s, STONE, f, &[shape[0], shape[w], shape[w + 1]], [-0.45, 0.0]);
        }
    }
    // The vault over the way in, in the same curve.
    let g = |p: [f32; 2], v: f32| SITE.p3(p[0], p[1] - 0.02, v);
    for w in round.windows(2) {
        let c = [g(w[0], v0 + 0.4), g(w[1], v0 + 0.4), g(w[1], 5.68), g(w[0], 5.68)];
        sheet3(s, C(0xcfc3a6), &c, SITE.p3(34.65, y - 300.0, 0.0));
    }
    for (r, high) in cheeks() {
        cube_on(s, &SITE, C(0x9c9a92), r, [46.0, high - 0.14]);
        cube_on(
            s,
            &SITE,
            WORN,
            [r[0] - 0.08, r[1] - 0.08, r[2] + 0.08, r[3] + 0.0],
            [high - 0.14, high],
        );
    }
    let at = SITE.p3(34.65, y + 2.3, -2.5);
    slab(
        s,
        BLACK,
        SITE.facing(-2.5),
        [34.64, 34.66],
        [y + 2.85, y + 3.28],
        [-0.01, 0.01],
    );
    cube(
        s,
        M(Mat::LitGlass),
        [at.x - 0.11, at.x + 0.11],
        [at.y + 0.1, at.y + 0.5],
        [at.z - 0.11, at.z + 0.11],
    );
    cube(
        s,
        BLACK,
        [at.x - 0.15, at.x + 0.15],
        [at.y + 0.5, at.y + 0.56],
        [at.z - 0.15, at.z + 0.15],
    );
    // The tiles of the way in.
    SITE.level(
        s,
        C(0x8b4a3b),
        &[[31.95, v0 + 0.5], [37.35, v0 + 0.5], [37.35, 5.45], [31.95, 5.45]],
        y + 0.012,
        true,
    );
}

/// The level bars of the steel windows: the panes are as high as they are wide.
fn bars(s: &mut Scene) {
    for run in outer() {
        let f = run.front();
        for h in run.holes.iter().filter(|h| matches!(h.fill, Fill::Glass(_))) {
            let rows = ((h.y[1] - h.y[0]) / 0.52).round() as usize;
            for i in 1..rows {
                let y = h.y[0] + (h.y[1] - h.y[0]) * i as f32 / rows as f32;
                slab(
                    s,
                    STEEL,
                    f,
                    [h.at[0] + 0.05, h.at[1] - 0.05],
                    [y - 0.012, y + 0.012],
                    [-0.26, -0.19],
                );
            }
        }
    }
}
