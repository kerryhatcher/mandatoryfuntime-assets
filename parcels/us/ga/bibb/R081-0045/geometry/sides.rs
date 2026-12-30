//! The other three sides, the roof, and the steel stair at the back.

use super::*;

const WHITE: Ink = C(0xd8d7d2);
/// The stair stands behind the building: its plan, in `u` and `v`.
const STAIR: [f32; 4] = [-3.7, 35.4, -0.9, 41.9];

pub fn draw(s: &mut Scene) {
    let [n, _, south, back] = PLAN;
    // The roof falls to the back.
    let roof = |v: f32| 11.65 - 0.95 * v / back;
    SITE.slope(
        s,
        [WHITE, M(Mat::Trim)],
        &[
            [n + 0.4, roof(0.4), 0.4],
            [south - 0.4, roof(0.4), 0.4],
            [south - 0.4, roof(back - 0.4), back - 0.4],
            [n + 0.4, roof(back - 0.4), back - 0.4],
        ],
    );
    SITE.cuboid(s, WHITE, [n + 0.36, -2.86], [13.9, 13.98], [21.56, 25.04]);
    for (u, from, to, top) in [
        (n + 0.2, 0.43, 5.0, TOP),
        (n + 0.2, 5.0, 20.0, 11.95),
        (n + 0.2, 20.0, back, 11.85),
        (south - 0.2, 5.0, 20.0, 11.5),
        (south - 0.2, 20.0, back, 11.4),
    ] {
        SITE.cuboid(s, C(0x8d5a4c), [u - 0.22, u + 0.22], [top, top + 0.06], [from, to]);
    }
    SITE.cuboid(
        s,
        C(0x8d5a4c),
        [n + 0.45, south - 0.45],
        [11.1, 11.16],
        [back - 0.42, back + 0.02],
    );
    poplar(s);
    draw_stair(s);
    // The stone turns the south corner, and stops.
    slab(s, LIMESTONE, SITE.right(south), [0.0, 1.0], [FOOT, STONE], [0.0, 0.06]);
    let behind = SITE.behind(back);
    for y in [3.4, 7.2] {
        for u in [-4.9, -1.5] {
            closed_arch(s, behind, u, [y, y + 2.2]);
        }
    }
    // The door out to the stair.
    slab(s, C(0x57534a), behind, [1.8, 2.8], [7.02, 9.1], [0.0, 0.04]);
    mural(s, SITE.right(south), [19.8, back], [-5.3, 2.5]);
    mural(s, behind, [-south, 0.6], [-5.9, 2.5]);
}

/// On Poplar Street the windows are set in even rows, all boarded, with a stone foot under the first storey.
fn poplar(s: &mut Scene) {
    let f = SITE.left(PLAN[0]);
    let back = PLAN[3];
    slab(s, LIMESTONE, f, [-5.0, 0.0], [FOOT, STONE], [0.0, 0.06]);
    slab(s, LIMESTONE, f, [-back, -5.0], [0.35, STONE], [0.0, 0.06]);
    for i in 0..9 {
        let u = -2.5 - 3.8 * i as f32;
        for (foot, top) in [(0.95, 3.3), (4.5, 6.7), (8.0, 9.7)] {
            boarded(s, f, u, 0.6, [foot, top]);
            slab(s, CREAM, f, [u - 0.85, u + 0.85], [top, top + 0.3], [0.0, 0.05]);
        }
        if i > 0 && i % 2 == 0 {
            boarded(s, f, u, 0.75, [-3.1, -1.4]);
        }
    }
}

fn closed_arch(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2]) {
    let line = arch(u, 0.55, top - 0.55, 0.55, 10);
    let outer: Vec<_> = line
        .iter()
        .map(|&[x, y]| [u + (x - u) * 1.4, top - 0.55 + (y - top + 0.55) * 1.4])
        .collect();
    poly(s, C(0x8f5243), f, &line, 0.03);
    slab(s, C(0x8f5243), f, [u - 0.55, u + 0.55], [foot, top - 0.55], [0.0, 0.03]);
    band(s, C(0x6f3328), f, &line, &outer, [0.0, 0.06]);
}

/// Black shapes on white, on a slanting grid: like the painting there in kind, and not a copy.
fn mural(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(s, WHITE, f, [a, b], [low, high], [0.0, 0.03]);
    let half = 0.3;
    let (across, up) = (((b - a) / half) as i32, ((high - low) / half) as i32);
    for i in 1..across {
        for j in 1..up {
            // Runs of cells share one lot, which gives long bars both ways.
            let (p, q) = ((i + j) / 2, (i - j + 400) / 2);
            let lot = |x: i32, y: i32| ((x as f32 * 12.989 + y as f32 * 78.233).sin() * 43758.547).rem_euclid(1.0);
            let black = if (p / 2 + q / 3) % 2 == 0 {
                lot(p / 4, q) > 0.45
            } else {
                lot(p, q / 4 + 90) > 0.5
            };
            if (i + j) % 2 == 0 && black {
                let (u, y) = (a + half * i as f32, low + half * j as f32);
                poly(
                    s,
                    C(0x17181b),
                    f,
                    &[[u - half, y], [u, y - half], [u + half, y], [u, y + half]],
                    0.045,
                );
            }
        }
    }
}

/// Four steel flights turn back on each other over a slab. Rails round it keep people off.
pub fn stair(m: &mut Model) {
    firm(m, Mat::Metal, STAIR, [FOOT, -5.75]);
    for plan in fence() {
        for y in [-5.7, -4.8, -3.75] {
            m.show(Mat::Metal, SITE.plan(plan), y, y + 0.05);
        }
    }
}

fn fence() -> [[f32; 4]; 3] {
    let [a, near, b, far] = STAIR;
    [
        [a, near, a + 0.04, far],
        [b - 0.04, near, b, far],
        [a + 0.04, far - 0.04, b - 0.04, far],
    ]
}

fn draw_stair(s: &mut Scene) {
    let [a, near, b, far] = STAIR;
    let middle = (a + b) / 2.0;
    let levels = [-5.75, -2.55, 0.65, 3.85, 7.0];
    let (v0, v1) = (near + 1.3, far - 1.3);
    for i in 0..4 {
        let (low, high) = (levels[i], levels[i + 1]);
        let (u, from, to) = if i % 2 == 0 {
            (a + 0.7, v0, v1)
        } else {
            (b - 0.7, v1, v0)
        };
        for side in [-0.55, 0.55] {
            beam(
                s,
                Mat::Metal,
                SITE.p3(u + side, low, from),
                SITE.p3(u + side, high, to),
                0.14,
            );
            beam(
                s,
                Mat::Metal,
                SITE.p3(u + side, low + 1.0, from),
                SITE.p3(u + side, high + 1.0, to),
                0.05,
            );
        }
        for k in 1..14 {
            let t = k as f32 / 14.0;
            let (y, v) = (low + (high - low) * t, from + (to - from) * t);
            SITE.cuboid(
                s,
                M(Mat::Steel),
                [u - 0.5, u + 0.5],
                [y - 0.02, y + 0.02],
                [v - 0.13, v + 0.13],
            );
        }
        // The landing at the top of each flight.
        let (l0, l1) = if i % 2 == 0 { (v1, far) } else { (near, v0) };
        SITE.cuboid(s, M(Mat::Steel), [a, b], [high - 0.08, high], [l0, l1]);
        for v in [l0 + 0.05, l1 - 0.05] {
            beam(
                s,
                Mat::Metal,
                SITE.p3(a + 0.05, high + 1.0, v),
                SITE.p3(b - 0.05, high + 1.0, v),
                0.05,
            );
        }
    }
    for (u, v) in [
        (a + 0.06, far - 0.1),
        (b - 0.06, far - 0.1),
        (a + 0.06, near + 0.1),
        (b - 0.06, near + 0.1),
        (middle, far - 0.1),
    ] {
        beam(s, Mat::Metal, SITE.p3(u, -5.8, v), SITE.p3(u, 8.0, v), 0.1);
    }
}
