//! The walls, the porch and the roof.

use super::*;

const POSTS: [f32; 4] = [0.15, 3.2, 6.7, WIDE - 0.15];
/// The small gable: its middle, half its width, and the height of its foot.
const GABLE: [f32; 3] = [4.45, 1.85, 34.05];

pub fn build(m: &mut Model) {
    m.floor(
        SITE.plan([0.0, PORCH, WIDE, 0.0]),
        STOOP,
        2.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    for u in POSTS {
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.08, PORCH + 0.1, u + 0.08, PORCH + 0.26]),
            STOOP,
            33.05,
        );
    }
    m.light(SITE.at(DOOR - 0.9, -0.4), STOOP + 1.8, 7_000.0, 4.0);
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    brickwork(
        s,
        YELLOW,
        f,
        [0.0, WIDE],
        [FOOT, HEAD],
        THICK,
        &[Gap::new(DOOR, HALF, [STOOP, FLOOR + HIGH], 0.0)],
    );
    // Painted brick below, and upright boards above it.
    let shelf = FLOOR + 0.95;
    let sides = [[0.0, DOOR - HALF - 0.1], [DOOR + HALF + 0.1, WIDE]];
    for [a, b] in sides {
        for i in 1..13 {
            let y = STOOP + 0.076 * i as f32;
            panel(s, LINE, f, [a, b], [y - 0.006, y + 0.006], 0.004);
        }
        slab(s, YELLOW, f, [a, b], [shelf, shelf + 0.05], [0.0, 0.065]);
        let mut u = a + 0.1;
        while u < b - 0.05 {
            panel(s, LINE, f, [u - 0.015, u + 0.015], [shelf + 0.05, HEAD], 0.012);
            u += 0.2;
        }
    }
    for u in [1.5, 7.1] {
        for x in [u - 0.4, u + 0.4] {
            near::window(s, f, x, 0.34, [FLOOR + 0.98, FLOOR + 2.1], 1);
        }
    }
    for x in [DOOR - HALF - 0.05, DOOR + HALF + 0.05] {
        slab(s, TRIM, f, [x - 0.05, x + 0.05], [STOOP, FLOOR + HIGH], [0.0, 0.04]);
    }
    slab(
        s,
        TRIM,
        f,
        [DOOR - HALF - 0.1, DOOR + HALF + 0.1],
        [FLOOR + HIGH, FLOOR + HIGH + 0.12],
        [0.0, 0.045],
    );
    s.letters(
        Mat::Charcoal,
        "1059",
        f.p(DOOR - 0.95, FLOOR + 1.5, 0.012),
        f.right,
        f.out,
        0.016,
    );
    for (f, way) in [(SITE.left(0.0), -1.0), (SITE.right(WIDE), 1.0)] {
        let span = |a: f32, b: f32| [(a * way).min(b * way), (a * way).max(b * way)];
        slab(s, YELLOW, f, span(0.0, DEEP), [FOOT, HEAD], [-THICK, 0.0]);
        near::boards(s, LINE, f, [FLOOR - 0.35, HEAD], |_| span(0.0, DEEP), None);
        let end = |v: f32| [v * way, roof(v) - 0.06];
        prism(
            s,
            YELLOW,
            f,
            &[[0.0, HEAD], [7.2 * way, HEAD], end(7.2), end(CREST), end(0.0)],
            [-THICK, 0.0],
        );
        prism(
            s,
            YELLOW,
            f,
            &[[7.2 * way, HEAD], [DEEP * way, HEAD], end(DEEP), end(7.2)],
            [-THICK, 0.0],
        );
        for (v, half, low) in [(1.8, 0.4, 0.75), (5.5, 0.4, 0.75), (8.55, 0.32, 1.1)] {
            near::window(s, f, v * way, half, [FLOOR + low, FLOOR + 2.1], 1);
        }
        for w in [[-0.15, CREST], [CREST, 7.2], [7.2, DEEP + 0.25]] {
            bar(
                s,
                TRIM,
                f,
                [w[0] * way, roof(w[0]) - 0.11],
                [w[1] * way, roof(w[1]) - 0.11],
                0.16,
                [0.17, 0.2],
            );
        }
    }
    let back = SITE.behind(DEEP);
    slab(s, YELLOW, back, [-WIDE, 0.0], [FOOT, HEAD], [-THICK, 0.0]);
    near::boards(s, LINE, back, [FLOOR - 0.35, HEAD], |_| [-WIDE, 0.0], None);
    for u in [1.15, 3.8, 7.75] {
        near::window(s, back, -u, 0.38, [FLOOR + 1.15, FLOOR + 2.05], 1);
    }
    roofs(s);
}

fn roofs(s: &mut Scene) {
    let (a, b) = (-0.2, WIDE + 0.2);
    let ink = [SHINGLE, TRIM];
    let at = |u: f32, v: f32| [u, roof(v), v];
    for [v, w] in [[-0.15, CREST], [CREST, 7.2], [7.2, DEEP + 0.25]] {
        SITE.slope(s, ink, &[at(a, v), at(b, v), at(b, w), at(a, w)]);
    }
    // The flatter roof of the porch, with its beam and ceiling.
    let out = PORCH - 0.2;
    SITE.slope(
        s,
        ink,
        &[
            [a, 33.38, out],
            [b, 33.38, out],
            [b, roof(-0.15) - 0.01, -0.15],
            [a, roof(-0.15) - 0.01, -0.15],
        ],
    );
    SITE.cuboid(s, TRIM, [a, b], [33.17, 33.32], [out, out + 0.05]);
    SITE.cuboid(s, TRIM, [0.0, WIDE], [33.05, 33.3], [PORCH + 0.08, PORCH + 0.28]);
    for u in [[0.02, 0.2], [WIDE - 0.2, WIDE - 0.02]] {
        SITE.cuboid(s, TRIM, u, [33.05, 33.3], [PORCH + 0.28, -0.05]);
    }
    SITE.level(
        s,
        TRIM,
        &[[0.0, PORCH], [WIDE, PORCH], [WIDE, 0.0], [0.0, 0.0]],
        33.29,
        false,
    );
    for u in [0.0, WIDE] {
        let f = if u == 0.0 { SITE.left(0.0) } else { SITE.right(WIDE) };
        let way = if u == 0.0 { -1.0 } else { 1.0 };
        prism(
            s,
            YELLOW,
            f,
            &[
                [out * way, 33.3],
                [-0.01 * way, 33.3],
                [-0.01 * way, roof(-0.15) - 0.07],
                [out * way, 33.32],
            ],
            [-0.1, -0.02],
        );
    }
    // The small gable, whose sides run back into the roof.
    let [c, half, foot] = GABLE;
    let (v, tip) = (0.2, 36.2);
    let meet = CREST - (RIDGE - tip) / 0.58;
    let f = SITE.facing(v);
    prism(
        s,
        YELLOW,
        f,
        &[[c - half, foot], [c + half, foot], [c, tip - 0.06]],
        [-0.1, 0.0],
    );
    let mut y = foot + 0.12;
    while y < tip - 0.2 {
        let wide = half * (tip - 0.06 - y) / (tip - 0.06 - foot);
        panel(s, LINE, f, [c - wide, c + wide], [y - 0.007, y + 0.007], 0.004);
        y += 0.13;
    }
    slab(s, TRIM, f, [c - 0.26, c + 0.26], [foot + 0.55, foot + 1.2], [0.0, 0.03]);
    for i in 0..7 {
        let y = foot + 0.6 + 0.08 * i as f32;
        slab(s, C(0x9aa0a2), f, [c - 0.2, c + 0.2], [y, y + 0.05], [0.0, 0.037]);
    }
    for way in [-1.0, 1.0] {
        let u = c + way * (half + 0.12);
        let low = foot - 0.12 * (tip - foot) / half;
        SITE.slope(
            s,
            ink,
            &[
                [c, tip, v - 0.2],
                [c, tip, meet],
                [c + way * half, roof(v), v],
                [u, low, v - 0.2],
            ],
        );
        bar(s, TRIM, f, [c, tip - 0.11], [u, low - 0.1], 0.16, [0.17, 0.2]);
    }
}
