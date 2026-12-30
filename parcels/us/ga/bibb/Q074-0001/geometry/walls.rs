//! The white boards, windows between dark shutters, the front door, and the balcony over it.

use super::*;

const UP: [f32; 2] = [44.85, 46.8];
const DOWN: [f32; 2] = [41.35, 43.35];

/// Six panes over six.
fn window(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2], shutters: bool) {
    let half = 0.52;
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot, top + 0.12],
        [0.0, 0.05],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.15, u + half + 0.15],
        [top + 0.12, top + 0.19],
        [0.0, 0.09],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.13, u + half + 0.13],
        [foot - 0.08, foot],
        [0.0, 0.1],
    );
    let middle = (foot + top) / 2.0;
    for (v, d) in [([foot + 0.05, middle - 0.02], 0.056), ([middle + 0.02, top], 0.056)] {
        panel(s, M(Mat::Glass), f, [u - half + 0.04, u + half - 0.04], v, d);
        for i in 1..3 {
            let at = u - half + i as f32 * half * 2.0 / 3.0;
            slab(s, WHITE, f, [at - 0.011, at + 0.011], v, [0.05, 0.066]);
        }
        let at = (v[0] + v[1]) / 2.0;
        slab(
            s,
            WHITE,
            f,
            [u - half + 0.04, u + half - 0.04],
            [at - 0.011, at + 0.011],
            [0.05, 0.064],
        );
    }
    if shutters {
        for way in [-1.0, 1.0] {
            let middle = u + way * (half + 0.36);
            slab(
                s,
                SHUTTER,
                f,
                [middle - 0.25, middle + 0.25],
                [foot, top + 0.05],
                [0.0, 0.06],
            );
            for v in [[foot + 0.08, foot + 0.92], [foot + 1.0, top - 0.03]] {
                slab(s, C(0x1a201f), f, [middle - 0.19, middle + 0.19], v, [0.06, 0.066]);
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let deep = WINGS[0][3];
    for (f, line, y) in [
        (facing(v0), [u0, u1], [FLOOR, CAPS]),
        (right(u1), [v0, deep], [FLOOR, CAPS]),
        (left(u0), [-deep, -v0], [40.2, CAPS]),
        (behind(deep), [-WINGS[0][2], -WINGS[0][0]], [40.2, 48.0]),
        (behind(deep), [-WINGS[1][2], -WINGS[1][0]], [40.2, 48.0]),
    ] {
        clapboards(s, LINE, f, line, y, 0.17);
    }
    // The corner beside the left end of the portico, and the posts at the other corners.
    for (f, u) in [
        (facing(v0), [u0, u0 + 0.5]),
        (left(u0), [-v0 - 0.6, -v0]),
        (left(u0), [-deep, -deep + 0.25]),
        (facing(v0), [u1 - 0.3, u1]),
        (right(u1), [v0, v0 + 0.3]),
        (right(u1), [deep - 0.25, deep]),
    ] {
        slab(s, WHITE, f, u, [FLOOR - 0.45, CAPS + 0.1], [0.0, 0.06]);
    }
    let f = facing(v0);
    for way in [-6.0, -3.0, 3.0, 6.0] {
        window(s, f, MIDDLE + way, UP, true);
        window(s, f, MIDDLE + way, DOWN, true);
    }
    for storey in [UP, DOWN] {
        for v in [4.3, 7.8, 12.4, 16.2] {
            window(s, left(u0), -v, storey, false);
            window(s, right(u1), v, storey, false);
        }
        for u in [-6.4, -3.2, 1.6, 5.3] {
            window(s, behind(deep), -u, storey, false);
        }
    }
    // The foot of the walls is plastered.
    for (f, line) in [
        (left(u0), [-deep, -v0]),
        (behind(deep), [-WINGS[0][2], -WINGS[0][0]]),
        (behind(deep), [-WINGS[1][2], -WINGS[1][0]]),
        (right(u1), [v1 + 0.02, deep]),
    ] {
        slab(s, SHADE, f, line, [40.08, 40.22], [0.0, 0.05]);
    }
    entrance(s, f);
    balcony(s, f);
}

/// The front door between narrow lights and flat posts, with a row of panes over it.
fn entrance(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    slab(s, WHITE, f, [m - 1.05, m + 1.05], [FLOOR, 43.25], [0.0, 0.05]);
    slab(s, WHITE, f, [m - 1.15, m + 1.15], [43.25, 43.42], [0.0, 0.12]);
    for way in [-1.0, 1.0] {
        for u in [0.52, 0.98] {
            slab(
                s,
                WHITE,
                f,
                [m + way * u - 0.07, m + way * u + 0.07],
                [FLOOR, 42.78],
                [0.05, 0.1],
            );
        }
        for i in 0..4 {
            let y = 41.25 + i as f32 * 0.37;
            panel(
                s,
                M(Mat::Glass),
                f,
                [m + way * 0.75 - 0.13, m + way * 0.75 + 0.13],
                [y, y + 0.33],
                0.056,
            );
        }
    }
    slab(s, WHITE, f, [m - 1.05, m + 1.05], [42.78, 42.86], [0.05, 0.11]);
    for i in 0..6 {
        let u = m + (i as f32 - 2.5) * 0.33;
        panel(s, M(Mat::Glass), f, [u - 0.145, u + 0.145], [42.9, 43.16], 0.056);
    }
    slab(
        s,
        C(0xd8d3c6),
        f,
        [m - 0.43, m + 0.43],
        [FLOOR + 0.02, 42.76],
        [0.05, 0.065],
    );
    for way in [-1.0, 1.0] {
        for v in [[40.85, 41.55], [41.7, 42.6]] {
            slab(
                s,
                SHADE,
                f,
                [m + way * 0.2 - 0.14, m + way * 0.2 + 0.14],
                v,
                [0.065, 0.075],
            );
        }
    }
    slab(s, M(Mat::Metal), f, [m + 0.34, m + 0.39], [41.58, 41.7], [0.065, 0.1]);
    // A lantern hangs under the balcony.
    let p = f.p(m, 0.0, 0.75);
    let p = [p.x, p.z];
    drum(s, IRON, p, (43.3, 0.01), (43.72, 0.01), 4, 0.0);
    drum(s, M(Mat::LitGlass), p, (42.92, 0.08), (43.2, 0.14), 6, 0.0);
    drum(s, IRON, p, (43.2, 0.16), (43.32, 0.03), 6, 0.0);
}

/// The balcony on two curved brackets, and the pair of windows that opens on it.
fn balcony(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    let floor = 44.1;
    slab(s, WHITE, f, [m - 1.25, m + 1.25], [floor - 0.2, floor], [0.0, 1.15]);
    slab(
        s,
        SHADE,
        f,
        [m - 1.15, m + 1.15],
        [floor - 0.3, floor - 0.2],
        [0.0, 1.02],
    );
    slab(
        s,
        WHITE,
        f,
        [m - 1.05, m + 1.05],
        [floor - 0.4, floor - 0.3],
        [0.0, 0.88],
    );
    for way in [-1.0, 1.0] {
        let side = Face::new(f.p(m + way * 1.24, 0.0, 0.06), -f.right);
        // The bracket is an S on its end: it swells at the top and tapers down the wall.
        let shape = [
            [0.0, 42.3],
            [0.1, 42.3],
            [0.12, 42.6],
            [0.2, 42.95],
            [0.42, 43.25],
            [0.62, 43.45],
            [0.66, 43.7],
            [0.0, 43.7],
        ];
        prism(s, WHITE, side, &shape, [-0.08, 0.08]);
        prism(
            s,
            WHITE,
            Face {
                right: -side.right,
                out: -side.out,
                ..side
            },
            &shape.map(|[u, v]| [-u, v]),
            [-0.08, 0.08],
        );
    }
    let post = |s: &mut Scene, u: f32, d: f32| {
        slab(
            s,
            WHITE,
            f,
            [u - 0.08, u + 0.08],
            [floor, floor + 0.84],
            [d - 0.08, d + 0.08],
        )
    };
    for way in [-1.0, 1.0] {
        post(s, m + way * 1.15, 1.05);
    }
    let edge = [
        [m - 1.15, HOUSE[1] - 0.05],
        [m - 1.15, HOUSE[1] - 1.05],
        [m + 1.15, HOUSE[1] - 1.05],
        [m + 1.15, HOUSE[1] - 0.05],
    ];
    for w in edge.windows(2) {
        let (f, half) = between(w[0], w[1]);
        slab(s, WHITE, f, [-half, half], [floor + 0.05, floor + 0.12], [-0.05, 0.05]);
        slab(s, WHITE, f, [-half, half], [floor + 0.7, floor + 0.8], [-0.065, 0.065]);
        let count = (half * 2.0 / 0.21).round() as usize;
        for i in 0..count {
            let p = f.p(-half + (i as f32 + 0.5) * half * 2.0 / count as f32, 0.0, 0.0);
            let y = floor + 0.12;
            lathe(
                s,
                WHITE,
                [p.x, p.z],
                &[
                    (y, 0.04),
                    (y + 0.06, 0.04),
                    (y + 0.18, 0.056),
                    (y + 0.4, 0.028),
                    (y + 0.48, 0.042),
                    (y + 0.58, 0.042),
                ],
                6,
                0.0,
            );
        }
    }
    slab(s, WHITE, f, [m - 0.85, m + 0.85], [floor, 46.92], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        let u = m + way * 0.39;
        panel(s, M(Mat::Glass), f, [u - 0.32, u + 0.32], [44.6, 46.8], 0.056);
        slab(s, WHITE, f, [u - 0.32, u + 0.32], [45.68, 45.74], [0.05, 0.07]);
        slab(s, WHITE, f, [u - 0.012, u + 0.012], [44.6, 46.8], [0.05, 0.064]);
        let u = m + way * 1.12;
        slab(s, SHUTTER, f, [u - 0.24, u + 0.24], [floor + 0.5, 46.85], [0.0, 0.06]);
    }
}
