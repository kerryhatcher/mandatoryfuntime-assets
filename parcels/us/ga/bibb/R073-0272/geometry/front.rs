//! The front on Mulberry Street.

use super::*;

/// The middle of the side bays, and of the piers between the bays, from the middle of the front.
pub const SIDE: f32 = 2.7;
const PIERS: [f32; 4] = [-3.88, -1.5, 1.5, 3.88];
/// Each bay: its middle, half the width of the arch over it, and how high that arch rises.
const BAYS: [(f32, f32, f32); 3] = [(-SIDE, 1.19, 0.86), (0.0, 1.5, 1.16), (SIDE, 1.19, 0.86)];
const HEADS: f32 = 11.4;
const BALCONY: f32 = 4.7;
const DEEP_BY: f32 = 1.05;

/// The line of an opening with an arched head, `more` metres larger than the opening.
fn line(u: f32, half: f32, [foot, spring]: [f32; 2], rise: f32, more: f32) -> Vec<[f32; 2]> {
    [[u - half - more, foot]]
        .into_iter()
        .chain(arch(u, half + more, spring, rise + more, 12))
        .chain([[u + half + more, foot]])
        .collect()
}

/// The height of the gable at `u`.
fn slope(u: f32) -> f32 {
    PEAK - (PEAK - ENDS) * u.abs() / HALF
}

pub fn draw(s: &mut Scene) {
    let f = north();
    street(s, f);
    balcony(s, f);
    for (u, ..) in BAYS {
        tall_window(s, f, u);
    }
    arches(s, f);
    gable(s, f);
}

fn street(s: &mut Scene, f: Face) {
    for u in PIERS {
        let half = if u.abs() > 2.0 { 0.2 } else { 0.3 };
        slab(s, STONE, f, [u - half, u + half], [FOOT, BALCONY - 0.25], [0.0, 0.08]);
    }
    // The shop window.
    let sizes = ([-0.35, 2.45], 0.8);
    poly(s, M(Mat::Glass), f, &line(0.0, 1.0, sizes.0, sizes.1, 0.0), 0.02);
    band(
        s,
        TAN,
        f,
        &line(0.0, 1.0, sizes.0, sizes.1, 0.0),
        &line(0.0, 1.0, sizes.0, sizes.1, 0.14),
        [0.0, 0.07],
    );
    slab(s, TAN, f, [-1.14, 1.14], [-0.47, -0.35], [0.0, 0.08]);
    for u in [-0.4, 0.4] {
        slab(s, TAN, f, [u - 0.025, u + 0.025], [-0.35, 2.35], [0.02, 0.05]);
    }
    let low: Vec<[f32; 2]> = arch(0.0, 0.4, 2.35, 0.4, 8);
    let high: Vec<[f32; 2]> = arch(0.0, 0.45, 2.35, 0.45, 8);
    band(s, TAN, f, &low, &high, [0.02, 0.05]);
    for i in 0..5 {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / 5.0;
        ring(
            s,
            TAN,
            f,
            [0.66 * a.cos(), 2.38 + 0.6 * a.sin()],
            0.1,
            0.14,
            [0.02, 0.05],
        );
    }
    // A long panel with round ends under it.
    frame(s, f, [-1.0, 1.0], [-0.8, -0.58], 0.0);
    // The two doors.
    for u in [-SIDE, SIDE] {
        let sizes = ([SILL, 2.55], 0.6);
        poly(s, TAN, f, &line(u, 0.6, sizes.0, sizes.1, 0.0), 0.02);
        band(
            s,
            TAN,
            f,
            &line(u, 0.6, sizes.0, sizes.1, 0.0),
            &line(u, 0.6, sizes.0, sizes.1, 0.14),
            [0.0, 0.07],
        );
        let light = |more: f32| -> Vec<[f32; 2]> { arch(u, 0.42 + more, 2.6, 0.42 + more, 10) };
        poly(s, M(Mat::Glass), f, &light(0.0), 0.035);
        slab(s, TAN, f, [u - 0.6, u + 0.6], [2.36, 2.52], [0.02, 0.07]);
        panel(s, M(Mat::Glass), f, [u - 0.42, u + 0.42], [0.22, 2.25], 0.035);
        for i in 1..4 {
            let at = u - 0.42 + i as f32 * 0.21;
            slab(s, TAN, f, [at - 0.015, at + 0.015], [0.22, 2.25], [0.035, 0.06]);
            slab(
                s,
                TAN,
                f,
                [at - 0.015, at + 0.015],
                [2.6, 2.6 + if i == 2 { 0.4 } else { 0.34 }],
                [0.035, 0.06],
            );
        }
        for v in [0.75, 1.3, 1.85] {
            slab(s, TAN, f, [u - 0.42, u + 0.42], [v - 0.015, v + 0.015], [0.035, 0.055]);
        }
        frame(s, f, [u - 0.38, u + 0.38], [-0.68, -0.22], 0.02);
        slab(s, C(0x9b8248), f, [u + 0.5, u + 0.54], [0.0, 0.22], [0.02, 0.08]);
    }
    // Panels over the openings, with a curved foot.
    for (u, half, bow) in [(-SIDE, 0.62, 0.12), (0.0, 1.05, 0.2), (SIDE, 0.62, 0.12)] {
        let shape = |less: f32| -> Vec<[f32; 2]> {
            let half = half - less;
            let foot = (0..=8)
                .map(|i| i as f32 / 4.0 - 1.0)
                .map(|t| [u + half * t, 3.48 + less + bow * (1.0 - t * t)]);
            foot.chain([[u + half, 4.2 - less], [u - half, 4.2 - less], [u - half, 3.48 + less]])
                .collect()
        };
        band(s, CREAM, f, &shape(0.045), &shape(0.0), [0.0, 0.04]);
    }
}

/// A thin frame of cream paint.
fn frame(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], d: f32) {
    for (u, v) in [
        ([u0, u1], [v0, v0 + 0.04]),
        ([u0, u1], [v1 - 0.04, v1]),
        ([u0, u0 + 0.04], [v0 + 0.04, v1 - 0.04]),
        ([u1 - 0.04, u1], [v0 + 0.04, v1 - 0.04]),
    ] {
        slab(s, CREAM, f, u, v, [d, d + 0.035]);
    }
}

fn balcony(s: &mut Scene, f: Face) {
    let wide = HALF - 0.02;
    slab(s, DEEP, f, [-wide, wide], [BALCONY - 0.2, BALCONY], [0.0, DEEP_BY]);
    slab(
        s,
        STONE,
        f,
        [-wide - 0.05, wide + 0.05],
        [BALCONY - 0.12, BALCONY - 0.04],
        [0.02, DEEP_BY + 0.07],
    );
    for u in PIERS {
        scroll(s, f, u, [3.55, BALCONY - 0.2], 0.9, 0.22);
    }
    let rail = |s: &mut Scene, f: Face, [u0, u1]: [f32; 2]| {
        slab(s, DEEP, f, [u0, u1], [BALCONY + 0.08, BALCONY + 0.14], [-0.035, 0.035]);
        slab(s, DEEP, f, [u0, u1], [BALCONY + 0.9, BALCONY + 0.98], [-0.055, 0.055]);
        let count = ((u1 - u0) / 0.19).round() as usize;
        for i in 0..count {
            let u = u0 + (i as f32 + 0.5) * (u1 - u0) / count as f32;
            slab(
                s,
                DEEP,
                f,
                [u - 0.022, u + 0.022],
                [BALCONY + 0.14, BALCONY + 0.9],
                [-0.022, 0.022],
            );
            for v in [0.24, 0.62] {
                slab(
                    s,
                    DEEP,
                    f,
                    [u - 0.045, u + 0.045],
                    [BALCONY + v, BALCONY + v + 0.14],
                    [-0.04, 0.04],
                );
            }
        }
    };
    let edge = f.moved(0.0, 0.0, DEEP_BY - 0.1);
    rail(s, edge, [-wide + 0.1, wide - 0.1]);
    for way in [-1.0, 1.0] {
        let side = Face::new(f.p(way * (wide - 0.08), 0.0, 0.0), f.right * way);
        // Along the side, out from the wall is to one hand or the other.
        let out = side.right.dot(f.out);
        rail(
            s,
            side,
            if out > 0.0 {
                [0.0, DEEP_BY - 0.1]
            } else {
                [0.1 - DEEP_BY, 0.0]
            },
        );
    }
    for u in PIERS {
        let u = if u.abs() > 2.0 { u.signum() * (wide - 0.08) } else { u };
        slab(
            s,
            STONE,
            edge,
            [u - 0.09, u + 0.09],
            [BALCONY, BALCONY + 1.04],
            [-0.09, 0.09],
        );
        let at = edge.p(u, 0.0, 0.0);
        lathe(
            s,
            STONE,
            [at.x, at.z],
            &[
                (BALCONY + 1.04, 0.04),
                (BALCONY + 1.09, 0.08),
                (BALCONY + 1.16, 0.08),
                (BALCONY + 1.24, 0.01),
            ],
            8,
            0.0,
        );
    }
}

/// A scrolled bracket that stands out from a wall, from its foot up to its head.
fn scroll(s: &mut Scene, f: Face, u: f32, [foot, head]: [f32; 2], deep: f32, half: f32) {
    let across = Face::new(f.p(u, 0.0, 0.0), f.right);
    let way = across.right.dot(f.out);
    let high = head - foot;
    let shape: [[f32; 2]; 7] = [
        [0.0, foot],
        [deep * 0.3, foot + high * 0.1],
        [deep * 0.42, foot + high * 0.42],
        [deep * 0.82, foot + high * 0.55],
        [deep, foot + high * 0.75],
        [deep, head],
        [0.0, head],
    ];
    let mut points: Vec<[f32; 2]> = shape.into_iter().map(|[d, v]| [d * way, v]).collect();
    if way < 0.0 {
        points.reverse();
    }
    prism(s, STONE, across, &points, [-half, half]);
}

/// A window of the second floor, down to the balcony, with round panes in its head.
fn tall_window(s: &mut Scene, f: Face, u: f32) {
    let half = if u == 0.0 { 0.76 } else { 0.54 };
    let (foot, spring) = (BALCONY, 7.95);
    let shape = |more: f32| line(u, half, [foot, spring], half, more);
    poly(s, M(Mat::Glass), f, &shape(0.0), 0.03);
    band(s, CREAM, f, &shape(-0.05), &shape(0.09), [0.0, 0.09]);
    band(s, STONE, f, &shape(0.09), &shape(0.27), [0.0, 0.16]);
    let bars = if u == 0.0 { vec![-0.27, 0.27] } else { vec![0.0] };
    for t in bars {
        slab(
            s,
            CREAM,
            f,
            [u + t - 0.02, u + t + 0.02],
            [foot, spring - 0.15],
            [0.03, 0.06],
        );
    }
    slab(s, CREAM, f, [u - half, u + half], [5.72, 5.8], [0.03, 0.08]);
    slab(s, CREAM, f, [u - half, u + half], [foot, foot + 0.16], [0.03, 0.07]);
    let count = if u == 0.0 { 5 } else { 4 };
    let r = half * if u == 0.0 { 0.27 } else { 0.3 };
    for i in 0..count {
        let a = std::f32::consts::PI * (i as f32 + 0.3) / (count as f32 - 0.4);
        ring(
            s,
            CREAM,
            f,
            [u + (half - r - 0.03) * a.cos(), spring + (half - r - 0.03) * a.sin()],
            r - 0.03,
            r,
            [0.03, 0.06],
        );
    }
}

/// The third floor: blind windows under three great arches that rest on brackets.
fn arches(s: &mut Scene, f: Face) {
    // The iron screens fill what is left under the gable.
    for (u0, u1) in [(-3.72, -1.72), (-1.28, 1.28), (1.72, 3.72)] {
        let top = |u: f32| slope(u) - 1.0;
        let mut points = vec![[u0, HEADS], [u1, HEADS], [u1, top(u1)]];
        if u0 < 0.0 && u1 > 0.0 {
            points.push([0.0, top(0.0)]);
        }
        points.push([u0, top(u0)]);
        poly(s, C(0x2b1719), f, &points, 0.012);
        let inside = |u: f32, v: f32| u > u0 + 0.06 && u < u1 - 0.06 && v < top(u) - 0.06;
        for i in 0..18 {
            for row in 0..10 {
                let (u, v) = (u0 + 0.1 + i as f32 * 0.15, 11.75 + row as f32 * 0.15);
                if inside(u, v) {
                    slab(
                        s,
                        STONE,
                        f,
                        [u - 0.075, u + 0.075],
                        [v - 0.012, v + 0.012],
                        [0.012, 0.035],
                    );
                    slab(
                        s,
                        STONE,
                        f,
                        [u - 0.012, u + 0.012],
                        [v - 0.075, v + 0.075],
                        [0.012, 0.03],
                    );
                }
            }
        }
        let middle = (u0 + u1) / 2.0;
        for t in [-0.62, 0.0, 0.62] {
            let u = middle + t;
            let v = top(u) - 0.24;
            ring(s, STONE, f, [u, v], 0.05, 0.15, [0.012, 0.05]);
        }
    }
    for (u, half, rise) in BAYS {
        let shape = |less: f32| -> Vec<[f32; 2]> { arch(u, half - less, HEADS, rise - less, 16) };
        poly(s, STONE, f, &shape(0.06), 0.06);
        band(s, STONE, f, &shape(0.22), &shape(0.0), [0.0, 0.38]);
        band(s, DEEP, f, &shape(0.34), &shape(0.22), [0.0, 0.2]);
        // The blind window.
        let (wide, foot, spring) = if u == 0.0 {
            (0.76, 9.75, 10.95)
        } else {
            (0.45, 9.6, 10.85)
        };
        let outline = |more: f32| line(u, wide, [foot, spring], wide * 0.95, more);
        poly(s, DEEP, f, &outline(0.0), 0.075);
        band(s, CREAM, f, &outline(0.0), &outline(0.08), [0.0, 0.13]);
        slab(
            s,
            CREAM,
            f,
            [u - wide - 0.08, u + wide + 0.08],
            [foot - 0.08, foot],
            [0.0, 0.13],
        );
        // A raised curve of stone under it.
        let sill = |low: f32| -> Vec<[f32; 2]> {
            (0..=8)
                .map(|i| i as f32 / 4.0 - 1.0)
                .map(|t| [u + (wide + 0.3) * t, low + 0.14 * (1.0 - t * t)])
                .collect()
        };
        band(s, STONE, f, &sill(9.02), &sill(9.14), [0.0, 0.1]);
    }
    for u in PIERS {
        slab(
            s,
            STONE,
            f,
            [u - 0.23, u + 0.23],
            [HEADS - 0.1, HEADS + 0.02],
            [0.0, 0.46],
        );
        slab(s, DEEP, f, [u - 0.2, u + 0.2], [HEADS - 0.18, HEADS - 0.1], [0.0, 0.42]);
        scroll(s, f, u, [10.25, HEADS - 0.18], 0.36, 0.15);
        slab(s, DEEP, f, [u - 0.09, u + 0.09], [10.05, 10.3], [0.0, 0.12]);
    }
}

fn gable(s: &mut Scene, f: Face) {
    prism(
        s,
        STONE,
        f,
        &[
            [-HALF, 13.0],
            [HALF, 13.0],
            [HALF, ENDS - 0.1],
            [0.0, PEAK - 0.1],
            [-HALF, ENDS - 0.1],
        ],
        [-0.35, 0.005],
    );
    let wide = HALF + 0.12;
    for way in [-1.0, 1.0] {
        for (drop, thick, d) in [(0.05, 0.12, 0.62), (0.17, 0.13, 0.5), (0.52, 0.12, 0.12)] {
            bar(
                s,
                CREAM,
                f,
                [way * wide, slope(wide) - drop],
                [0.0, PEAK - drop],
                thick,
                [-0.36, d],
            );
        }
        for i in 0..11 {
            let u = way * (0.2 + i as f32 * 0.375);
            let v = slope(u) - 0.23;
            slab(s, CREAM, f, [u - 0.08, u + 0.08], [v - 0.2, v], [0.1, 0.44]);
        }
    }
}
