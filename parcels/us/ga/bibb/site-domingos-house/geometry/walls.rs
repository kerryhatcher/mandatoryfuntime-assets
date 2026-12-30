//! The board walls, windows with black shutters, the front door, and the balcony over it.

use super::*;

const UPSTAIRS: [f32; 2] = [44.3, 46.1];
const DOWNSTAIRS: [f32; 2] = [40.05, 42.1];

/// Six panes over six.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot, top + 0.12],
        [0.0, 0.045],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.15, u + half + 0.15],
        [foot - 0.09, foot],
        [0.0, 0.075],
    );
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.07, middle - 0.03], [middle + 0.03, top - 0.03]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.04, u + half - 0.04], v, 0.05);
        for i in 1..3 {
            let at = u - half + i as f32 * half * 2.0 / 3.0;
            slab(s, WHITE, f, [at - 0.012, at + 0.012], v, [0.05, 0.06]);
        }
        let at = (v[0] + v[1]) / 2.0;
        slab(
            s,
            WHITE,
            f,
            [u - half + 0.04, u + half - 0.04],
            [at - 0.012, at + 0.012],
            [0.05, 0.059],
        );
    }
}

fn shutters(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    for way in [-1.0, 1.0] {
        let u = u + way * (half * 1.5 + 0.11);
        let half = half * 0.5;
        slab(s, BLACK, f, [u - half, u + half], [foot, top], [0.0, 0.05]);
        let count = ((top - foot) / 0.16) as usize;
        for i in 0..count {
            let v = foot + (i as f32 + 0.5) * (top - foot) / count as f32;
            slab(
                s,
                C(0x2c3032),
                f,
                [u - half + 0.05, u + half - 0.05],
                [v - 0.03, v + 0.03],
                [0.05, 0.06],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    boards(s);
    let f = facing(HOUSE[1]);
    for u in [-6.15, -3.1, 3.1, 6.15] {
        for storey in [UPSTAIRS, DOWNSTAIRS] {
            window(s, f, MIDDLE + u, 0.52, storey);
            shutters(s, f, MIDDLE + u, 0.52, storey);
        }
    }
    entrance(s, f);
    balcony(s, f);
    for (f, way) in [(right(HOUSE[2]), 1.0), (left(HOUSE[0]), -1.0)] {
        for v in [7.4, 10.0, 12.6, 15.4] {
            for storey in [UPSTAIRS, DOWNSTAIRS] {
                window(s, f, way * v, 0.5, storey);
                shutters(s, f, way * v, 0.5, storey);
            }
        }
    }
    let f = behind(HOUSE[3]);
    for u in [-6.9, -4.0, -0.8, 2.4, 5.2] {
        window(s, f, -u, 0.5, [44.75, 46.0]);
        if u != -0.8 {
            shutters(s, f, -u, 0.5, [44.75, 46.0]);
        }
    }
    let low = [40.9, 42.6];
    let f = behind(REAR[3]);
    for u in [-3.4, 3.2, 5.4] {
        window(s, f, -u, 0.45, low);
    }
    glass_doors(s, f, 0.6, map::ground(at(-0.6, REAR[3] + 0.4)) + 0.03);
    for (f, us) in [
        (behind(EAST[3]), [-10.6, -8.4]),
        (right(EAST[2]), [18.8, 21.3]),
        (facing(EAST[1]), [8.6, 10.8]),
        (left(LONG[0]), [-20.0, -23.2]),
        (left(LONG[0]), [-26.2, -29.0]),
        (behind(LONG[3]), [6.6, 10.4]),
        (right(LONG[2]), [26.0, 28.6]),
    ] {
        for u in us {
            window(s, f, u, 0.45, low);
        }
    }
}

/// Wide flush boards on the front, clapboards on the rest, and a board at each corner.
fn boards(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    clapboards(s, LINE, facing(v0), [u0, u1], [FLOOR, 46.7], 0.32);
    for (f, line) in [(right(u1), [v0, v1]), (left(u0), [-v1, -v0]), (behind(v1), [-u1, -u0])] {
        clapboards(s, LINE, f, line, [FLOOR, CAPS], 0.17);
        slab(s, SHADE, f, line, [FOOT, FLOOR - 0.1], [0.0, 0.03]);
    }
    // The square piers behind the last columns, on both sides of the corner.
    for u in [u0, u1 - 0.7] {
        slab(s, WHITE, facing(v0), [u, u + 0.7], [FLOOR, CAPS - 0.3], [0.0, 0.07]);
        slab(
            s,
            WHITE,
            facing(v0),
            [u - 0.05, u + 0.75],
            [CAPS - 0.3, CAPS + 0.1],
            [0.0, 0.12],
        );
    }
    for (f, a) in [(right(u1), v0), (left(u0), -v0 - 0.7)] {
        slab(s, WHITE, f, [a, a + 0.7], [FLOOR - 0.1, CAPS - 0.3], [0.0, 0.07]);
        slab(s, WHITE, f, [a - 0.05, a + 0.75], [CAPS - 0.3, CAPS], [0.0, 0.115]);
    }
    for f in [right(u1).moved(v1 - 0.2, 0.0, 0.0), left(u0).moved(-v1, 0.0, 0.0)] {
        slab(s, WHITE, f, [0.0, 0.2], [FLOOR - 0.1, CAPS], [0.0, 0.03]);
    }
    for r in [REAR, EAST, LONG] {
        let [u0, v0, u1, v1] = r;
        for (f, line) in [
            (right(u1), [v0, v1]),
            (left(u0), [-v1, -v0]),
            (behind(v1), [-u1, -u0]),
            (facing(v0), [u0, u1]),
        ] {
            clapboards(s, LINE, f, line, [40.1, 43.4], 0.17);
            for u in [line[0], line[1] - 0.14] {
                slab(s, WHITE, f, [u, u + 0.14], [FOOT, 43.4], [0.0, 0.03]);
            }
            slab(s, WHITE, f, line, [43.3, 43.6], [0.0, 0.04]);
        }
    }
}

/// A dark door with panels, narrow lights at its sides and over it, in a frame with a deep shelf.
fn entrance(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    slab(s, WHITE, f, [m - 1.5, m + 1.5], [FLOOR, 42.35], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        let u = m + way * 1.33;
        slab(s, WHITE, f, [u - 0.17, u + 0.17], [FLOOR, 42.3], [0.05, 0.08]);
        slab(s, SHADE, f, [u - 0.09, u + 0.09], [FLOOR + 0.4, 42.1], [0.08, 0.085]);
        let u = m + way * 0.8;
        slab(s, BLACK, f, [u - 0.16, u + 0.16], [FLOOR + 0.02, 41.35], [0.05, 0.055]);
        for i in 0..4 {
            let v = 40.0 + i as f32 * 0.33;
            panel(s, M(Mat::Glass), f, [u - 0.11, u + 0.11], [v, v + 0.29], 0.06);
        }
        // Lamps on the wall.
        let p = f.p(m + way * 1.85, 0.0, 0.1);
        drum(s, M(Mat::LitGlass), [p.x, p.z], (41.35, 0.05), (41.6, 0.075), 6, 0.0);
        drum(s, M(Mat::Charcoal), [p.x, p.z], (41.6, 0.09), (41.74, 0.01), 6, 0.0);
    }
    slab(s, BLACK, f, [m - 0.96, m + 0.96], [41.45, 42.05], [0.05, 0.055]);
    for i in 0..6 {
        let u = m + (i as f32 - 2.5) * 0.31;
        panel(s, M(Mat::Glass), f, [u - 0.135, u + 0.135], [41.52, 41.98], 0.06);
    }
    slab(
        s,
        C(0x33231f),
        f,
        [m - 0.55, m + 0.55],
        [FLOOR + 0.02, 41.38],
        [0.05, 0.065],
    );
    for way in [-1.0, 1.0] {
        for v in [[39.6, 40.2], [40.35, 41.25]] {
            slab(
                s,
                C(0x241815),
                f,
                [m + way * 0.26 - 0.19, m + way * 0.26 + 0.19],
                v,
                [0.065, 0.072],
            );
        }
    }
    slab(s, M(Mat::Metal), f, [m + 0.44, m + 0.49], [40.22, 40.34], [0.065, 0.08]);
    slab(s, WHITE, f, [m - 1.58, m + 1.58], [42.35, 42.72], [0.0, 0.1]);
    slab(s, WHITE, f, [m - 1.72, m + 1.72], [42.72, 42.84], [0.0, 0.24]);
}

/// The balcony on a deep white shelf, with a door like the one below.
fn balcony(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    slab(s, WHITE, f, [m - 1.3, m + 1.3], [43.1, 43.3], [0.0, 0.85]);
    slab(s, WHITE, f, [m - 1.42, m + 1.42], [43.3, 43.66], [0.0, 1.0]);
    slab(s, WHITE, f, [m - 1.48, m + 1.48], [43.66, 43.74], [0.0, 1.06]);
    let rail = |s: &mut Scene, u: [f32; 2], d: [f32; 2]| {
        slab(s, WHITE, f, u, [43.8, 43.88], d);
        slab(s, WHITE, f, u, [44.5, 44.6], d);
    };
    rail(s, [m - 1.4, m + 1.4], [0.86, 0.98]);
    let turned = |s: &mut Scene, u: f32, d: f32| {
        let p = f.p(u, 0.0, d);
        lathe(
            s,
            WHITE,
            [p.x, p.z],
            &[
                (43.88, 0.04),
                (43.95, 0.025),
                (44.1, 0.055),
                (44.32, 0.025),
                (44.45, 0.045),
                (44.5, 0.045),
            ],
            6,
            0.0,
        );
    };
    for i in 0..15 {
        turned(s, m - 1.18 + i as f32 * 2.36 / 14.0, 0.92);
    }
    for way in [-1.0_f32, 1.0] {
        let u = m + way * 1.34;
        rail(s, [u - 0.06, u + 0.06], [0.0, 0.86]);
        slab(s, WHITE, f, [u - 0.08, u + 0.08], [43.74, 44.64], [0.84, 1.0]);
        for i in 0..5 {
            turned(s, u, 0.1 + i as f32 * 0.16);
        }
    }
    slab(s, WHITE, f, [m - 1.1, m + 1.1], [43.74, 46.3], [0.0, 0.045]);
    for i in 0..6 {
        let u = m + (i as f32 - 2.5) * 0.31;
        panel(s, M(Mat::Glass), f, [u - 0.135, u + 0.135], [45.75, 46.15], 0.05);
    }
    for (u, half) in [(-0.8, 0.12), (0.8, 0.12), (-0.24, 0.19), (0.24, 0.19)] {
        for i in 0..3 {
            let v = 44.65 + i as f32 * 0.33;
            panel(s, M(Mat::Glass), f, [m + u - half, m + u + half], [v, v + 0.29], 0.05);
        }
    }
}

fn glass_doors(s: &mut Scene, f: Face, u: f32, foot: f32) {
    slab(s, WHITE, f, [u - 1.05, u + 1.05], [foot, foot + 2.3], [0.0, 0.045]);
    for x in [-0.72, -0.24, 0.24, 0.72] {
        for i in 0..4 {
            let v = foot + 0.35 + i as f32 * 0.45;
            panel(s, M(Mat::Glass), f, [u + x - 0.17, u + x + 0.17], [v, v + 0.4], 0.05);
        }
    }
}
