//! The boards, windows, doors, the garage under the wing, the roofs and the two white chimneys.

use super::*;

const RIDGE: [f32; 2] = [7.0, 37.25];
/// The height at which the steep roof meets the low one of the porch.
pub const BREAK: f32 = 34.3;
const BACK: [f32; 2] = [12.4, 34.6];
/// The ridge of the wing: how far across, and its height.
const WING_RIDGE: [f32; 2] = [-3.9, 35.45];

const TALL: Sash = Sash {
    panes: [3, 3],
    shutters: true,
    cornice: false,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

pub fn draw(s: &mut Scene) {
    walls(s);
    back(s);
    roofs(s);
}

fn walls(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    for (f, line, y) in [
        (SITE.facing(v0), [u0, u1], [FLOOR, BEAM + 0.2]),
        (SITE.left(u0), [-WING[3], -v0], [30.4, 34.1]),
        (SITE.right(u1), [v0, v1], [30.4, 34.4]),
        (SITE.behind(v1), [-u1, -WING[2]], [30.4, 34.4]),
        (SITE.right(WING[2]), [v1, WING[3]], [30.4, 34.1]),
        (SITE.behind(WING[3]), [-WING[2], -WING[0]], [30.4, 34.1]),
    ] {
        clapboards(s, LINE, f, line, y, 0.17);
    }
    for (f, line) in [
        (SITE.left(u0), [-WING[3], -v0]),
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -WING[2]]),
        (SITE.right(WING[2]), [v1, WING[3]]),
    ] {
        slab(s, M(Mat::RedBrick), f, line, [FOOT, 30.3], [0.0, 0.02]);
        slab(s, SHADE, f, line, [30.3, 30.4], [0.0, 0.05]);
    }
    for (f, u) in [
        (SITE.left(u0), [-v0 - 0.22, -v0]),
        (SITE.right(u1), [v0, v0 + 0.22]),
        (SITE.right(u1), [v1 - 0.22, v1]),
        (SITE.facing(v0), [u0, u0 + 0.22]),
        (SITE.facing(v0), [u1 - 0.22, u1]),
    ] {
        slab(s, WHITE, f, u, [30.4, BEAM + 0.2], [0.0, 0.035]);
    }
    let front = SITE.facing(v0);
    for u in [-5.35, -3.0, 3.35, 5.75] {
        window(s, &PAINT, front, [u, 0.48], [31.05, 33.0], TALL);
    }
    slab(
        s,
        WHITE,
        front,
        [MIDDLE - 0.68, MIDDLE + 0.68],
        [FLOOR, 33.12],
        [0.0, 0.05],
    );
    panel(
        s,
        M(Mat::Glass),
        front,
        [MIDDLE - 0.5, MIDDLE + 0.5],
        [32.88, 33.05],
        0.056,
    );
    leaf(s, front, [MIDDLE, 0.48], [FLOOR, 32.8], [C(0x22302b), C(0x16211d)]);
    for v in [4.2, 9.4] {
        window(
            s,
            &PAINT,
            SITE.right(u1),
            [v, 0.48],
            [31.4, 33.3],
            Sash { panes: [3, 2], ..TALL },
        );
        window(
            s,
            &PAINT,
            SITE.left(u0),
            [-v, 0.48],
            [31.4, 33.3],
            Sash { panes: [3, 2], ..TALL },
        );
    }
    window(s, &PAINT, SITE.left(u0), [-15.2, 0.45], [31.4, 33.1], PLAIN);
}

/// The back, with four windows over a garage that has a wide window of many panes, a door and an open bay.
fn back(s: &mut Scene) {
    let f = SITE.behind(WING[3]);
    for u in [-2.5, -0.1, 2.7, 5.6] {
        window(s, &PAINT, f, [u, 0.42], [31.6, 32.9], PLAIN);
    }
    slab(s, SHADE, f, [-WING[2], -WING[0]], [30.3, 30.4], [0.0, 0.05]);
    slab(s, WHITE, f, [-3.1, -0.6], [27.7, 29.9], [0.0, 0.05]);
    for (i, j) in (0..4).flat_map(|i| (0..4).map(move |j| (i, j))) {
        let (u, y) = (-3.0 + i as f32 * 0.58, 27.8 + j as f32 * 0.5);
        panel(s, M(Mat::Glass), f, [u + 0.02, u + 0.54], [y + 0.02, y + 0.46], 0.056);
    }
    leaf(s, f, [0.3, 0.45], [27.15, 29.4], [C(0x59605c), C(0x434946)]);
    slab(s, WHITE, f, [1.3, 5.6], [27.0, 29.8], [0.0, 0.04]);
    panel(s, C(0x15181a), f, [1.45, 5.45], [27.0, 29.65], 0.045);
    window(s, &PAINT, SITE.behind(HOUSE[3]), [-5.4, 0.42], [31.6, 32.9], PLAIN);
    for v in [13.4, 16.6] {
        window(s, &PAINT, SITE.right(WING[2]), [v, 0.45], [31.5, 33.1], PLAIN);
    }
}

fn roofs(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let (l, r, line) = (u0 - 0.4, u1 + 0.4, 1.5);
    let ([v, y], [bv, by]) = (RIDGE, BACK);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[[l, BREAK, line], [r, BREAK, line], [r, y, v], [l, y, v]],
    );
    SITE.slope(s, [ROOF, WHITE], &[[l, y, v], [r, y, v], [r, by, bv], [l, by, bv]]);
    // The gables at both ends, with a slatted vent, and the boards along their edges.
    let rise = |at: f32| if at < v { BREAK + (y - BREAK) * (at - line) / (v - line) } else { y + (by - y) * (at - v) / (bv - v) } - 0.07;
    let shape = [[v0, 34.3], [v0, rise(v0)], [v, rise(v)], [v1, rise(v1)], [v1, 34.3]];
    for (f, way) in [(SITE.right(u1), 1.0), (SITE.left(u0), -1.0)] {
        poly(s, WHITE, f, &shape.map(|[a, b]| [a * way, b]), 0.0);
        for i in 1..16 {
            let at = 34.4 + i as f32 * 0.17;
            let (a, b) = (
                line + (at + 0.07 - BREAK) / (y - BREAK) * (v - line),
                v + (y - 0.07 - at) / (y - by) * (bv - v),
            );
            let (a, b) = (a.max(v0) * way, b.min(v1) * way);
            slab(s, LINE, f, [a.min(b), a.max(b)], [at - 0.012, at], [0.0, 0.012]);
        }
        for (a, b) in [([line, BREAK], [v, y]), ([v, y], [bv, by])] {
            bar(
                s,
                WHITE,
                f,
                [a[0] * way, a[1] - 0.12],
                [b[0] * way, b[1] - 0.12],
                0.18,
                [0.33, 0.4],
            );
        }
        slab(s, WHITE, f, [v * way - 0.24, v * way + 0.24], [35.3, 36.1], [0.0, 0.04]);
        for i in 0..6 {
            slab(
                s,
                C(0x5a5f60),
                f,
                [v * way - 0.17, v * way + 0.17],
                [35.37 + i as f32 * 0.115, 35.44 + i as f32 * 0.115],
                [0.04, 0.046],
            );
        }
    }
    let ([ru, ry], end) = (WING_RIDGE, WING[3] + 0.35);
    let (wl, wr) = (WING[0] - 0.4, WING[2] + 0.4);
    // The slopes of the wing go in under the back slope of the cottage.
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[[wl, 34.1, v1 + 0.1], [wl, 34.1, end], [ru, ry, end], [ru, ry, 10.5]],
    );
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[[ru, ry, 10.5], [ru, ry, end], [wr, 34.1, end], [wr, 34.1, v1 + 0.1]],
    );
    let f = SITE.behind(WING[3]);
    let edge = |u: f32| if u < ru { 34.1 + (ry - 34.1) * (u - wl) / (ru - wl) } else { ry + (34.1 - ry) * (u - ru) / (wr - ru) } - 0.07;
    poly(
        s,
        WHITE,
        f,
        &[
            [-WING[2], 34.05],
            [-WING[2], edge(WING[2])],
            [-ru, edge(ru)],
            [-WING[0], edge(WING[0])],
            [-WING[0], 34.05],
        ],
        0.0,
    );
    slab(s, SHADE, f, [-ru - 0.4, -ru + 0.4], [34.2, 34.95], [0.0, 0.04]);
    for i in 0..6 {
        slab(
            s,
            C(0x5a5f60),
            f,
            [-ru - 0.32, -ru + 0.32],
            [34.27 + i as f32 * 0.11, 34.33 + i as f32 * 0.11],
            [0.04, 0.046],
        );
    }
    for (a, b) in [([-wl, 34.1], [-ru, ry]), ([-ru, ry], [-wr, 34.1])] {
        bar(
            s,
            WHITE,
            f,
            [a[0], a[1] - 0.12],
            [b[0], b[1] - 0.12],
            0.18,
            [0.28, 0.35],
        );
    }
    for u in [-4.6, 4.8] {
        SITE.cuboid(s, WHITE, [u - 0.42, u + 0.42], [36.6, 38.75], [6.2, 6.8]);
        SITE.cuboid(s, WHITE, [u - 0.5, u + 0.5], [38.3, 38.4], [6.12, 6.88]);
        SITE.cuboid(s, SHADE, [u - 0.6, u + 0.6], [38.75, 38.9], [6.02, 6.98]);
    }
}
