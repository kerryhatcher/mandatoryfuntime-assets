//! The front on Poplar Street, and what else is seen from outside.

use super::*;

const BRICK: Ink = C(0x8f4a36);
const LINE: Ink = C(0x7b3e2e);
const PEBBLES: Ink = C(0xb3a69b);
const JOINT: Ink = C(0x77695f);
const STAIN: Ink = C(0x9a8f85);
const PANEL: Ink = C(0x1f2429);
const GLASS: Ink = C(0x4a5459);
const FRAME: Ink = C(0x9c9c98);
const LEDGE: Ink = C(0xc4c3bd);
pub const TOP: f32 = 15.4;
/// The glass between the piers, and how far it stands back.
pub const GLAZED: [f32; 2] = [1.74, 7.14];
pub const DEEP: f32 = 0.6;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let [a, b] = GLAZED;
    for u in [[0.0, a], [b, WIDE]] {
        slab(s, BRICK, f, u, [FOOT, TOP - 0.1], [-0.3, 0.0]);
        for i in 0..52 {
            let y = 5.3 + 0.19 * i as f32;
            slab(s, LINE, f, u, [y, y + 0.015], [0.0, 0.004]);
        }
    }
    for (g, u) in [(SITE.right(a), [0.0, DEEP]), (SITE.left(b), [-DEEP, 0.0])] {
        slab(s, BRICK, g, u, [STOOP - 0.1, 12.12], [-0.1, 0.0]);
    }
    // Three rows of six panels full of pebbles, dark with rain at the top.
    slab(s, JOINT, f, [a, b], [12.34, TOP - 0.1], [-0.3, -0.05]);
    let step = (b - a) / 6.0;
    for i in 0..6 {
        let u = a + step * i as f32;
        for (y0, y1) in [(12.36, 13.27), (13.3, 14.28), (14.31, TOP - 0.12)] {
            slab(s, PEBBLES, f, [u + 0.012, u + step - 0.012], [y0, y1], [-0.05, -0.03]);
        }
        let low = 14.75 - 0.22 * ((i * 5) % 3) as f32;
        slab(
            s,
            STAIN,
            f,
            [u + 0.012, u + step - 0.012],
            [low, TOP - 0.13],
            [-0.03, -0.028],
        );
    }
    slab(s, C(0x55585a), f, [-0.03, WIDE], [TOP - 0.1, TOP], [-0.34, 0.05]);
    slab(s, LEDGE, f, [a, b], [12.12, 12.34], [-DEEP, 0.12]);
    slab(s, LEDGE, f, [a, b], [8.45, 8.74], [-DEEP, 0.14]);
    let g = SITE.facing(DEEP);
    upstairs(s, g);
    shop(s, g);
    // The rest: brick at the sides and behind, a grey roof with a hatch, and the low part.
    let paints = Paints {
        brick: BRICK,
        cap: C(0x8d8b85),
        roof: C(0x77797a),
        frame: FRAME,
        glass: GLASS,
    };
    let windows: Vec<_> = [1.8, 5.8].map(|u| Gap::new(-u, 0.6, [10.6, 12.4], 0.0)).into();
    ROW.draw(s, &SITE, &paints, TOP - 0.05, &windows);
    SITE.cuboid(s, C(0x8c8e8e), [5.1, 6.8], [14.4, 15.0], [8.6, 10.0]);
    for u in [1.4, 2.2] {
        SITE.cuboid(s, C(0x5e6162), [u - 0.12, u + 0.12], [14.4, 15.05], [10.6, 10.85]);
    }
    let [u0, v0, u1, v1] = BEHIND;
    SITE.cuboid(s, C(0x7d4a3a), [u0, u1], [FOOT, 8.2], [v0, v1]);
    SITE.slope(
        s,
        [C(0x7b4433), C(0x5a3a30)],
        &[
            [u0, 8.4, v0],
            [u1, 8.4, v0],
            [u1, 8.24, v1 + 0.15],
            [u0, 8.24, v1 + 0.15],
        ],
    );
}

/// A sheet of glass or of dark board between the uprights.
fn field(s: &mut Scene, f: Face, paint: Ink, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(s, paint, f, [a, b], [low, high], [-0.1, -0.05]);
}

fn upstairs(s: &mut Scene, f: Face) {
    let [a, b] = GLAZED;
    let step = (b - a) / 6.0;
    field(s, f, PANEL, [a, b], [8.74, 9.6]);
    field(s, f, GLASS, [a, b], [9.6, 10.03]);
    field(s, f, C(0x353d43), [a, b], [10.03, 10.84]);
    field(s, f, GLASS, [a, b], [10.84, 11.24]);
    field(s, f, PANEL, [a, b], [11.24, 12.12]);
    for i in 0..=6 {
        let u = a + step * i as f32;
        // The top row has only every second upright.
        let high = if i % 2 == 0 { 12.12 } else { 11.24 };
        slab(
            s,
            FRAME,
            f,
            [(u - 0.035).max(a), (u + 0.035).min(b)],
            [8.74, high],
            [-0.05, 0.02],
        );
    }
    for (y, half) in [
        (8.78, 0.04),
        (9.6, 0.05),
        (10.03, 0.02),
        (10.84, 0.02),
        (11.24, 0.05),
        (12.08, 0.04),
    ] {
        slab(s, FRAME, f, [a, b], [y - half, y + half], [-0.05, 0.015]);
    }
}

fn shop(s: &mut Scene, f: Face) {
    let [a, b] = GLAZED;
    let step = (b - a) / 6.0;
    let at = |i: usize| a + step * i as f32;
    slab(s, C(0x8b8880), f, [a, b], [FOOT, STOOP + 0.05], [-0.1, 0.02]);
    field(s, f, C(0x2b3236), [a, b], [STOOP + 0.05, 8.45]);
    // Seen through the glass: a stair going up, a wooden wall, and pale ones.
    for (u, y, paint) in [
        ([at(1) + 0.3, at(2) - 0.05], [5.7, 7.8], C(0x5d3423)),
        ([at(2) + 0.05, at(3) - 0.3], [5.7, 7.8], C(0x6b6f68)),
        ([at(4) + 0.5, at(5) - 0.1], [5.7, 7.75], C(0x676b64)),
        ([at(5) + 0.55, at(6) - 0.05], [5.7, 7.7], C(0x6b6f68)),
        ([at(4) + 0.05, at(6) - 0.05], [7.95, 8.4], C(0x5f665f)),
    ] {
        slab(s, paint, f, u, y, [-0.05, -0.047]);
    }
    for i in 0..5 {
        let u = a + 0.5 + 0.2 * i as f32;
        slab(
            s,
            C(0x6b6f68),
            f,
            [u, u + 0.2],
            [7.9, 8.0 + 0.09 * i as f32],
            [-0.05, -0.047],
        );
    }
    slab(s, PANEL, f, [at(2), at(4)], [7.88, 8.45], [-0.05, 0.0]);
    s.letters(Mat::Trim, "678", f.p(at(3), 8.16, 0.01), f.right, f.out, 0.045);
    for (i, high) in [
        (0, 8.45),
        (1, 7.83),
        (2, 8.45),
        (3, 7.83),
        (4, 8.45),
        (5, 7.83),
        (6, 8.45),
    ] {
        slab(
            s,
            FRAME,
            f,
            [(at(i) - 0.03).max(a), (at(i) + 0.03).min(b)],
            [STOOP + 0.05, high],
            [-0.05, 0.02],
        );
    }
    slab(s, FRAME, f, [a, b], [7.8, 7.88], [-0.05, 0.022]);
    // The door, with a notice on it.
    let (l, r) = (at(3) + 0.03, at(4) - 0.03);
    for u in [[l, l + 0.07], [r - 0.07, r]] {
        slab(s, C(0xb0b0ab), f, u, [STOOP + 0.05, 7.8], [-0.05, 0.03]);
    }
    for y in [[STOOP + 0.05, 5.8], [6.64, 6.7], [7.7, 7.8]] {
        slab(s, C(0xb0b0ab), f, [l + 0.07, r - 0.07], y, [-0.05, 0.03]);
    }
    slab(s, C(0xc9cac6), f, [l + 0.28, l + 0.54], [6.75, 7.35], [-0.05, -0.04]);
}
