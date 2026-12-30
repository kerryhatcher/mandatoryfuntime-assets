//! The upper floor of the three lower shops, with their cornices and the year they were built.

use super::*;

/// The windows of each shop.
const WINDOWS: [[f32; 3]; 3] = [[11.1, 13.3, 15.55], [18.65, 20.85, 23.1], [26.2, 28.47, 30.75]];

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for (i, at) in WINDOWS.iter().enumerate() {
        let (a, b) = (ENDS[i], ENDS[i + 1]);
        let windows = at.map(|u| Gap::new(u, 0.5, [0.32, 3.12], 0.0));
        let shop = [
            Gap::new(13.15, 3.2, [-5.6, -1.92], 0.0),
            Gap::new(20.78, 3.18, [-5.6, -1.92], 0.0),
            Gap::new(28.45, 3.15, [-5.6, -1.92], 0.0),
        ][i];
        let all: Vec<_> = windows.iter().copied().chain([shop]).collect();
        brickwork(s, BRICK, f, [a, b], [FOOT, 6.0], 0.3, &all);
        for (j, w) in windows.iter().enumerate() {
            cased(
                s,
                f,
                w,
                if i == 1 { [3, 2] } else { [2, 1] },
                if i == 1 && j == 1 {
                    None
                } else {
                    Some((BLIND, [1.0, 0.5, 1.0][(i + j) % 3]))
                },
            );
            gable(s, [SAGE, PALE], f, w, 0.66);
            slab(
                s,
                MAROON,
                f,
                [w.u - 0.6, w.u + 0.6],
                [w.top() + 0.2, w.top() + 0.26],
                [0.0, 0.1],
            );
        }
        vents(s, [C(0x2d2a24), SAGE], f, at, 4.95, [0.38, 0.15]);
        // A course of brick that steps down round each vent.
        let mut from = a + 0.1;
        for &u in at {
            slab(s, DARK_BRICK, f, [from, u - 0.68], [4.98, 5.05], [0.0, 0.03]);
            slab(s, DARK_BRICK, f, [u - 0.72, u + 0.72], [4.56, 4.63], [0.0, 0.03]);
            for x in [u - 0.7, u + 0.7] {
                slab(s, DARK_BRICK, f, [x - 0.02, x + 0.02], [4.63, 5.05], [0.0, 0.025]);
            }
            from = u + 0.68;
        }
        slab(s, DARK_BRICK, f, [from, b - 0.1], [4.98, 5.05], [0.0, 0.03]);
        slab(s, C(0x8b8a85), f, [at[1] - 0.2, at[1] + 0.2], [5.42, 5.6], [0.0, 0.3]);
        crown(s, f, [a, b], i);
        shelf(s, f, [a, b]);
    }
    slab(s, C(0xaeaaa0), f, [TALL, END], [0.07, 0.31], [0.0, 0.07]);
    for u in [TALL + 0.17, ENDS[1], ENDS[2], END - 0.19] {
        block_at(s, f, u, [5.7, 7.3], 0.5);
        block_at(s, f, u, [-1.28, -0.25], 0.46);
    }
}

/// A cornice, with what stands on it: a gable on two of the shops, and an arch on the third.
fn crown(s: &mut Scene, f: Face, [a, b]: [f32; 2], which: usize) {
    slab(s, MAROON, f, [a, b], [5.92, 6.02], [0.0, 0.1]);
    slab(s, PALE, f, [a, b], [6.02, 6.62], [0.0, 0.07]);
    if which < 2 {
        slab(s, MAROON, f, [a, b], [6.4, 6.46], [0.0, 0.12]);
        let count = 42;
        for i in 0..count {
            let u = a + 0.25 + (b - a - 0.5) * i as f32 / (count - 1) as f32;
            slab(s, PALE, f, [u - 0.045, u + 0.045], [6.46, 6.62], [0.07, 0.2]);
        }
    }
    slab(s, MAROON, f, [a, b], [6.62, 6.8], [-0.1, 0.32]);
    slab(s, SAGE, f, [a, b], [6.8, 7.04], [-0.14, 0.46]);
    let middle = [12.95, 20.6, 28.4][which];
    let brackets = if which < 2 {
        [middle - 1.2, middle + 1.2]
    } else {
        [27.1, 29.7]
    };
    for u in brackets {
        slab(s, SAGE, f, [u - 0.1, u + 0.1], [6.35, 6.64], [0.0, 0.32]);
        slab(s, SAGE, f, [u - 0.08, u + 0.08], [6.05, 6.35], [0.0, 0.18]);
    }
    let year = |s: &mut Scene, y: f32| {
        let p = f.moved(middle, y, 0.16);
        s.letters(Mat::Maroon, "1890", p.at, p.right, p.out, 0.045);
    };
    if which < 2 {
        prism(
            s,
            PALE,
            f,
            &[[middle - 1.4, 7.04], [middle + 1.4, 7.04], [middle, 8.18]],
            [-0.1, 0.14],
        );
        let behind = SITE.behind(0.1);
        poly(
            s,
            PALE,
            behind,
            &[[-middle - 1.4, 7.04], [-middle + 1.4, 7.04], [-middle, 8.18]],
            0.0,
        );
        for side in [-1.0, 1.0] {
            bar(
                s,
                MAROON,
                f,
                [middle + side * 1.42, 7.1],
                [middle, 8.16],
                0.12,
                [-0.12, 0.3],
            );
            bar(
                s,
                SAGE,
                f,
                [middle + side * 1.55, 7.13],
                [middle, 8.3],
                0.13,
                [-0.16, 0.44],
            );
        }
        year(s, 7.36);
    } else {
        let ring = |r: f32| arch(middle, r, 7.02, r * 0.76, 16);
        let inner = ring(1.12);
        prism(s, C(0x4d5663), f, &inner, [-0.1, 0.12]);
        let back: Vec<_> = ring(1.5).iter().map(|&[u, y]| [-u, y]).collect();
        poly(s, C(0x4d5663), SITE.behind(0.13), &back, 0.0);
        band(s, PALE, f, &inner, &ring(1.36), [-0.12, 0.16]);
        band(s, MAROON, f, &ring(1.36), &ring(1.46), [-0.12, 0.34]);
        band(s, SAGE, f, &ring(1.46), &ring(1.56), [-0.14, 0.44]);
        // The teeth inside the arch.
        for i in 0..17 {
            let turn = 0.17 + 2.8 * i as f32 / 16.0;
            let at = |r: f32| [middle + r * turn.cos(), 7.02 + r * 0.76 * turn.sin()];
            bar(s, SAGE, f, at(1.12), at(1.34), 0.07, [0.1, 0.24]);
        }
        lathe(
            s,
            MAROON,
            [f.p(middle, 0.0, 0.2).x, f.p(middle, 0.0, 0.2).z],
            &[(8.18, 0.16), (8.32, 0.16), (8.44, 0.06), (8.52, 0.08), (8.6, 0.02)],
            8,
            0.0,
        );
        year(s, 7.24);
    }
}

/// The boards and mouldings over a shop front.
fn shelf(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, MAROON, f, u, [-1.92, -1.78], [0.0, 0.1]);
    slab(s, CREAM, f, u, [-1.78, -0.84], [0.0, 0.13]);
    slab(s, OLIVE, f, u, [-1.36, -1.24], [0.0, 0.24]);
    slab(s, MAROON, f, u, [-0.84, -0.74], [0.0, 0.22]);
    slab(s, SAGE, f, u, [-0.74, -0.56], [0.0, 0.34]);
    slab(s, CREAM, f, u, [-0.56, -0.44], [0.0, 0.42]);
}

/// The carved block at the end of a cornice.
fn block_at(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], out: f32) {
    let tall = high - low;
    slab(
        s,
        OLIVE,
        f,
        [u - 0.16, u + 0.16],
        [low, low + tall * 0.45],
        [0.0, out * 0.6],
    );
    slab(
        s,
        OLIVE,
        f,
        [u - 0.18, u + 0.18],
        [low + tall * 0.45, high],
        [-0.16, out],
    );
    slab(
        s,
        MAROON,
        f,
        [u - 0.09, u + 0.09],
        [low + tall * 0.55, high - 0.12],
        [0.0, out + 0.02],
    );
    slab(
        s,
        SAGE,
        f,
        [u - 0.12, u + 0.12],
        [high, high + 0.1],
        [out * 0.2, out * 0.8],
    );
}
