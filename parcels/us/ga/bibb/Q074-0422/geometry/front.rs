//! The front on Poplar Street.

use super::{west::*, *};

const GREEN: Ink = C(0x26332f);
const GLASS: Ink = C(0x33414a);
const STEEL: Ink = C(0xb9bdbe);

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    for u in [[0.75, 6.12], [6.92, wide - 0.8]] {
        arches(s, &SITE, u, GREEN);
    }
    pier(s, &SITE, [0.0, 0.75], FOOT);
    pier(s, &SITE, [wide - 0.8, wide], FOOT);
    // The pier in the middle ends over the awning.
    pier(s, &SITE, [6.12, 6.92], 2.68);
    awning(s, &SITE, [0.78, wide - 0.84], [0.72, 2.66], 1.35);
    // The shop front: dark frames, glass with tall blinds behind it, and a pair of doors in the middle.
    let (a, b) = (0.75, wide - 0.8);
    let (head, door) = (LINTEL, [5.62, 7.42]);
    slab(s, GREEN, f, [a, b], [1.0, head], [-0.3, -0.06]);
    for (from, to, panes) in [(a, door[0], 3), (door[1], b, 3)] {
        slab(s, GREEN, f, [from, to], [FOOT, -1.62], [-0.3, -0.05]);
        slab(s, GLASS, f, [from, to], [-1.62, 1.0], [-0.3, -0.16]);
        for i in 0..=panes {
            let u = (from + (to - from) * i as f32 / panes as f32).clamp(from + 0.05, to - 0.05);
            slab(s, GREEN, f, [u - 0.05, u + 0.05], [-1.62, 1.0], [-0.16, -0.05]);
        }
        let count = ((to - from) / 0.2) as usize;
        for i in 1..count {
            let u = from + (to - from) * i as f32 / count as f32;
            slab(s, C(0x74685f), f, [u - 0.045, u + 0.045], [-1.6, 0.98], [-0.16, -0.145]);
        }
    }
    let [p, q] = door;
    slab(s, GREEN, f, [p, q], [FOOT, -2.14], [-0.3, -0.05]);
    slab(s, GREEN, f, [p, q], [0.22, 1.0], [-0.3, -0.07]);
    s.letters(Mat::Trim, "552", f.p((p + q) / 2.0, 0.6, -0.06), f.right, f.out, 0.035);
    slab(s, GLASS, f, [p, q], [-2.14, 0.22], [-0.3, -0.14]);
    let middle = (p + q) / 2.0;
    for (x, y) in [(p, middle - 0.01), (middle + 0.01, q)] {
        for u in [[x, x + 0.09], [y - 0.09, y]] {
            slab(s, STEEL, f, u, [-2.14, 0.22], [-0.14, -0.06]);
        }
        for y0 in [-2.14, -1.02, 0.12] {
            slab(s, STEEL, f, [x + 0.09, y - 0.09], [y0, y0 + 0.1], [-0.14, -0.065]);
        }
    }
    for u in [middle - 0.14, middle + 0.14] {
        slab(s, STEEL, f, [u - 0.015, u + 0.015], [-1.3, -0.75], [-0.06, 0.0]);
    }
    sign(s);
}

/// A white sign that hangs from the last pier, with a ring round two letters.
fn sign(s: &mut Scene) {
    let u = ROW.wide - 0.4;
    let iron = C(0x1d1d20);
    for y in [1.72, 3.78] {
        slab(
            s,
            iron,
            SITE.facing(0.0),
            [u - 0.025, u + 0.025],
            [y, y + 0.05],
            [0.0, 1.35],
        );
    }
    for (f, way) in [(SITE.left(u - 0.025), 1.0), (SITE.right(u + 0.025), -1.0)] {
        slab(
            s,
            C(0xd7d6d0),
            f,
            if way > 0.0 { [0.2, 1.3] } else { [-1.3, -0.2] },
            [1.82, 3.7],
            [-0.02, 0.0],
        );
        let v = way * 0.75;
        ring(s, C(0x55565a), f, [v, 2.76], 0.4, 0.42, [0.0, 0.008]);
        s.letters(Mat::Charcoal, "DW", f.p(v, 2.76, 0.01), f.right, f.out, 0.045);
        for (y, word) in [(3.38, "DANNENBERG"), (2.14, "WEST LOFTS")] {
            s.letters(Mat::Charcoal, word, f.p(v, y, 0.01), f.right, f.out, 0.014);
        }
    }
}
