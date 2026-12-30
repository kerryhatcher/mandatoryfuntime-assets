//! The walls: boards, windows with their shutters, and the porch.

use super::*;

const WINDOW: [f32; 2] = [43.75, 46.15];
const POSTS: [f32; 4] = [-3.85, -1.3, 1.3, 3.85];
/// The foot of the beam over the porch.
const BEAM: f32 = 46.75;

fn boards(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2]) {
    clapboards(s, LAP, f, [u0, u1], [low, high], 0.2);
    slab(s, WHITE, f, [u0, u1], [low - 0.28, low], [0.0, 0.04]);
    for u in [u0 + 0.1, u1 - 0.1] {
        slab(s, WHITE, f, [u - 0.1, u + 0.1], [low, high], [0.0, 0.035]);
    }
}

/// A sash window with nine panes over nine, and louvred shutters.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], shutters: bool) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.09, u + half + 0.09],
        [foot - 0.06, top + 0.12],
        [0.0, 0.045],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.14, u + half + 0.14],
        [top + 0.12, top + 0.18],
        [0.0, 0.08],
    );
    let middle = (foot + top) / 2.0;
    for [low, high] in [[foot, middle - 0.02], [middle + 0.02, top]] {
        panel(s, M(Mat::Glass), f, [u - half, u + half], [low, high], 0.055);
        for i in 1..3 {
            let t = i as f32 / 3.0;
            let (a, b) = (u - half + 2.0 * half * t, low + (high - low) * t);
            slab(s, WHITE, f, [a - 0.011, a + 0.011], [low, high], [0.055, 0.065]);
            slab(
                s,
                WHITE,
                f,
                [u - half, u + half],
                [b - 0.011, b + 0.011],
                [0.055, 0.065],
            );
        }
    }
    if shutters {
        for way in [-1.0, 1.0] {
            let at = u + way * (half + 0.36);
            slab(
                s,
                BLACK,
                f,
                [at - 0.24, at + 0.24],
                [foot - 0.04, top + 0.06],
                [0.0, 0.05],
            );
            for [low, high] in [[foot + 0.08, middle - 0.06], [middle + 0.06, top - 0.06]] {
                let count = ((high - low) / 0.11) as usize;
                for i in 0..count {
                    let v = low + (i as f32 + 0.5) * 0.11;
                    slab(
                        s,
                        C(0x4a4442),
                        f,
                        [at - 0.18, at + 0.18],
                        [v - 0.02, v + 0.02],
                        [0.05, 0.06],
                    );
                }
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    for way in [-1.0, 1.0] {
        let u = way * WING;
        let f = facing(FRONT);
        boards(s, f, [u - HALF, u + HALF], [FLOOR, EAVES - 0.1]);
        for side in [-1.02, 1.02] {
            window(s, f, u + side, 0.5, WINDOW, true);
        }
        // The side that looks on the porch, and the outer one with its chimney.
        let (inner, outer) = if way < 0.0 {
            (right(u + HALF), left(u - HALF))
        } else {
            (left(u - HALF), right(u + HALF))
        };
        let v = |a: f32, b: f32| if way < 0.0 { [a, b] } else { [-b, -a] };
        boards(s, inner, v(FRONT, STEP - 0.3), [FLOOR, EAVES - 0.1]);
        window(s, inner, if way < 0.0 { -2.6 } else { 2.6 }, 0.42, WINDOW, true);
        let v = |a: f32, b: f32| if way > 0.0 { [a, b] } else { [-b, -a] };
        boards(s, outer, v(FRONT, 2.6), [FLOOR, EAVES - 0.1]);
        for at in [-2.3, 1.5] {
            window(s, outer, if way > 0.0 { at } else { -at }, 0.45, WINDOW, false);
        }
    }
    let (l, r) = (left(-7.2), right(6.7));
    boards(s, l, [-12.1, -2.6], [FLOOR, EAVES - 0.1]);
    boards(s, r, [2.6, 12.1], [FLOOR, EAVES - 0.1]);
    for v in [4.6, 7.2, 9.8] {
        window(s, l, -v, 0.45, WINDOW, false);
        window(s, r, v, 0.45, WINDOW, false);
    }
    for v in [14.0, 17.4] {
        window(s, left(-4.4), -v, 0.45, [44.2, 45.9], false);
        window(s, right(8.3), v, 0.45, [44.2, 45.9], false);
    }
    for u in [-2.0, 1.9, 5.8] {
        window(s, behind(19.6), -u, 0.45, [44.2, 45.9], false);
    }
    porch(s);
}

fn porch(s: &mut Scene) {
    let f = facing(WALL);
    for u in [-2.65, 2.65] {
        window(s, f, u, 0.45, [43.8, 45.75], true);
    }
    // The door: narrow lights at its sides, and a fan above.
    slab(s, WHITE, f, [-0.95, 0.95], [FLOOR, 45.6], [0.0, 0.05]);
    let line = |r: f32| arch(0.0, 0.92 * r, 45.6, 0.48 * r, 16);
    poly(s, M(Mat::Glass), f, &line(1.0), 0.03);
    band(s, WHITE, f, &line(0.96), &line(1.14), [0.0, 0.07]);
    for i in 1..8 {
        let a = std::f32::consts::PI * i as f32 / 8.0;
        bar(
            s,
            WHITE,
            f,
            [0.0, 45.6],
            [0.9 * a.cos(), 45.6 + 0.46 * a.sin()],
            0.022,
            [0.03, 0.05],
        );
    }
    slab(s, WHITE, f, [-1.0, 1.0], [45.52, 45.6], [0.05, 0.08]);
    slab(s, BLACK, f, [-0.45, 0.45], [FLOOR, 45.45], [0.05, 0.065]);
    for u in [-0.2, 0.2] {
        panel(s, M(Mat::Glass), f, [u - 0.15, u + 0.15], [44.5, 45.3], 0.07);
        slab(s, C(0x4a4442), f, [u - 0.15, u + 0.15], [43.6, 44.3], [0.065, 0.075]);
    }
    for u in [-0.7, 0.7] {
        panel(s, M(Mat::Glass), f, [u - 0.12, u + 0.12], [44.2, 45.42], 0.055);
        slab(s, C(0xd6d4cf), f, [u - 0.14, u + 0.14], [43.5, 44.08], [0.05, 0.06]);
    }
    // Flat posts, with diamonds and beads cut through.
    let f = facing(STEP - 0.05);
    for u in POSTS {
        cuboid(
            s,
            WHITE,
            [u - 0.18, u + 0.18],
            [FLOOR, BEAM],
            [STEP - 0.05, STEP + 0.05],
        );
        cuboid(
            s,
            WHITE,
            [u - 0.21, u + 0.21],
            [FLOOR, FLOOR + 0.12],
            [STEP - 0.1, STEP + 0.1],
        );
        cuboid(
            s,
            WHITE,
            [u - 0.21, u + 0.21],
            [BEAM - 0.5, BEAM - 0.42],
            [STEP - 0.1, STEP + 0.1],
        );
        for g in [f, behind(STEP + 0.05)] {
            let u = if g.out == f.out { u } else { -u };
            for (v, half, tall) in [
                (43.85, 0.07, 0.17),
                (44.62, 0.09, 0.24),
                (45.1, 0.085, 0.17),
                (45.4, 0.075, 0.13),
                (45.64, 0.06, 0.1),
                (46.0, 0.04, 0.06),
                (46.13, 0.04, 0.06),
            ] {
                poly(
                    s,
                    BLACK,
                    g,
                    &[[u - half, v], [u, v - tall], [u + half, v], [u, v + tall]],
                    0.012,
                );
            }
        }
        // A curled bracket on each open side.
        for way in [-1.0, 1.0] {
            if u + way * 0.5 < 3.8 && u + way * 0.5 > -3.8 {
                let foot = u + way * 0.18;
                for (a, b) in [
                    ([foot, BEAM - 0.42], [foot + way * 0.14, BEAM - 0.2]),
                    ([foot + way * 0.14, BEAM - 0.2], [foot + way * 0.34, BEAM - 0.16]),
                    ([foot + way * 0.34, BEAM - 0.16], [foot + way * 0.5, BEAM - 0.02]),
                ] {
                    bar(s, WHITE, f, a, b, 0.07, [-0.07, -0.02]);
                }
            }
        }
    }
    for way in [-1.0, 1.0] {
        let ends = [f32::min(way * 1.48, way * 3.67), f32::max(way * 1.48, way * 3.67)];
        for [low, high] in [[0.78, 0.86], [0.1, 0.16]] {
            cuboid(s, WHITE, ends, [FLOOR + low, FLOOR + high], [STEP - 0.04, STEP + 0.04]);
        }
        for i in 0..13 {
            let u = ends[0] + (i as f32 + 0.5) * (ends[1] - ends[0]) / 13.0;
            cuboid(
                s,
                WHITE,
                [u - 0.022, u + 0.022],
                [FLOOR + 0.16, FLOOR + 0.78],
                [STEP - 0.022, STEP + 0.022],
            );
        }
    }
    cuboid(
        s,
        WHITE,
        [-WING + HALF, WING - HALF],
        [BEAM, EAVES - 0.02],
        [STEP - 0.12, STEP + 0.12],
    );
    cuboid(
        s,
        WHITE,
        [-WING + HALF, WING - HALF],
        [BEAM + 0.2, BEAM + 0.28],
        [STEP + 0.12, WALL],
    );
}
