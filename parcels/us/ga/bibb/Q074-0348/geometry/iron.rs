//! The cast iron of the rails: ovals that hang from a curl, with a lyre every now and then.

use super::*;

pub const TALL: f32 = 0.88;

/// A rail along a face, from the height `y` of its floor.
pub fn rail(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: f32) {
    for (v, thick) in [(0.06, 0.02), (0.14, 0.012), (TALL - 0.09, 0.012), (TALL, 0.022)] {
        slab(s, GREEN, f, [a, b], [y + v - thick, y + v], [-0.018, 0.018]);
    }
    let count = (((b - a) / 0.215).round() as usize).max(1);
    let wide = (b - a) / count as f32;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * wide;
        if i % 6 == 3 {
            lyre(s, f, u, y);
        } else {
            oval(s, f, u, y);
        }
    }
}

fn oval(s: &mut Scene, f: Face, u: f32, y: f32) {
    slab(
        s,
        GREEN,
        f,
        [u - 0.009, u + 0.009],
        [y + 0.14, y + TALL - 0.1],
        [-0.008, 0.008],
    );
    let line = |r: f32| {
        (0..8)
            .map(|i| std::f32::consts::TAU * i as f32 / 8.0)
            .map(|a| [u + r * a.cos(), y + 0.33 + (r + 0.09) * a.sin()])
            .collect::<Vec<_>>()
    };
    both(s, f, &line(0.052), &line(0.074));
    for way in [-1.0, 1.0] {
        bar(
            s,
            GREEN,
            f,
            [u, y + 0.55],
            [u + way * 0.075, y + 0.68],
            0.022,
            [-0.008, 0.008],
        );
        bar(
            s,
            GREEN,
            f,
            [u + way * 0.075, y + 0.68],
            [u + way * 0.03, y + 0.78],
            0.02,
            [-0.007, 0.007],
        );
    }
}

fn lyre(s: &mut Scene, f: Face, u: f32, y: f32) {
    for way in [-1.0, 1.0] {
        for w in [[0.0, 0.18], [0.085, 0.27], [0.06, 0.46], [0.095, 0.62], [0.05, 0.76]].windows(2) {
            bar(
                s,
                GREEN,
                f,
                [u + way * w[0][0], y + w[0][1]],
                [u + way * w[1][0], y + w[1][1]],
                0.026,
                [-0.009, 0.009],
            );
        }
        slab(
            s,
            GREEN,
            f,
            [u + way * 0.025 - 0.005, u + way * 0.025 + 0.005],
            [y + 0.22, y + 0.62],
            [-0.005, 0.005],
        );
    }
    slab(
        s,
        GREEN,
        f,
        [u - 0.085, u + 0.085],
        [y + 0.6, y + 0.625],
        [-0.012, 0.012],
    );
}

/// A closed band that shows from both sides.
fn both(s: &mut Scene, f: Face, inner: &[[f32; 2]], outer: &[[f32; 2]]) {
    for i in 0..inner.len() {
        let j = (i + 1) % inner.len();
        let corners = [inner[i], outer[i], outer[j], inner[j]];
        for d in [-0.008, 0.008] {
            let at = corners.map(|[u, v]| f.p(u, v, d));
            sheet3(s, GREEN, &at, at[0] + f.out * d.signum() * 500.0);
        }
    }
}

/// A post at a corner, with a leaf shaped like a flame on top.
pub fn post(s: &mut Scene, [x, z]: [f32; 2], y: f32) {
    cube(
        s,
        GREEN,
        [x - 0.022, x + 0.022],
        [y, y + TALL + 0.03],
        [z - 0.022, z + 0.022],
    );
    lathe(
        s,
        GREEN,
        [x, z],
        &[
            (y + TALL + 0.03, 0.045),
            (y + TALL + 0.06, 0.045),
            (y + TALL + 0.08, 0.02),
            (y + TALL + 0.14, 0.05),
            (y + TALL + 0.29, 0.004),
        ],
        8,
        0.0,
    );
}
