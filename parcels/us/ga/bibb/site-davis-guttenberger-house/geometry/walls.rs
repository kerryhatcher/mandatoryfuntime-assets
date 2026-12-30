//! The clapboard walls, windows with shutters, the front doors, and the coloured window of the tower.

use super::*;
use crate::batch::{edges, outward};

const UPSTAIRS: [f32; 2] = [55.5, 57.2];
/// The windows on the porch go down to its floor.
const LONG: [f32; 2] = [FLOOR + 0.06, 53.0];
const DOWNSTAIRS: [f32; 2] = [51.1, 52.95];

fn sash(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot, top + 0.12],
        [0.0, 0.045],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.14, u + half + 0.14],
        [foot - 0.08, foot],
        [0.0, 0.075],
    );
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.07, middle - 0.03], [middle + 0.03, top - 0.03]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.04, u + half - 0.04], v, 0.05);
        slab(s, CREAM, f, [u - 0.014, u + 0.014], v, [0.05, 0.06]);
    }
}

fn shutter(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, SHUTTER, f, [u - half, u + half], [foot, top], [0.0, 0.05]);
    let count = ((top - foot) / 0.15) as usize;
    for i in 0..count {
        let v = foot + (i as f32 + 0.5) * (top - foot) / count as f32;
        slab(
            s,
            C(0x25383f),
            f,
            [u - half + 0.05, u + half - 0.05],
            [v - 0.03, v + 0.03],
            [0.05, 0.06],
        );
    }
}

fn window(s: &mut Scene, f: Face, u: f32, half: f32, tall: [f32; 2]) {
    sash(s, f, u, half, tall);
    for way in [-1.0, 1.0] {
        shutter(s, f, u + way * (half * 1.5 + 0.11), half * 0.5, tall);
    }
}

pub fn draw(s: &mut Scene) {
    boards(s);
    // The bay: three sides at the front, with long windows on the porch.
    for w in BAY.windows(2) {
        let (f, half) = between(w[0], w[1]);
        if half < 1.5 {
            window(s, f, 0.0, 0.4, UPSTAIRS);
            window(s, f, 0.0, 0.4, LONG);
        } else {
            for u in [-1.4, 1.2] {
                window(s, f, u, 0.42, UPSTAIRS);
                window(s, f, u, 0.42, DOWNSTAIRS);
            }
        }
    }
    let f = facing(TOWER[1]);
    for u in [0.85, 2.05] {
        sash(s, f, u, 0.46, UPSTAIRS);
    }
    shutter(s, f, 2.86, 0.22, UPSTAIRS);
    coloured(s, f);
    entrance(s, f);
    // The room at the right, and its cut corner.
    for (w, u) in [([ROOM[0], ROOM[1]], 0.85), ([ROOM[1], ROOM[2]], 0.0)] {
        window(s, between(w[0], w[1]).0, u, 0.42, DOWNSTAIRS);
    }
    window(s, right(ROOM[2][0]), 10.7, 0.42, DOWNSTAIRS);
    let (l, r, b) = (left(WING[0]), right(WING[2]), behind(WING[3]));
    for storey in [UPSTAIRS, DOWNSTAIRS] {
        window(s, l, -14.5, 0.45, storey);
        window(s, r, 14.5, 0.45, storey);
    }
    for u in [2.2, 5.0, 7.4] {
        window(s, b, -u, 0.42, UPSTAIRS);
    }
    for u in [2.6, 6.6] {
        window(s, behind(LEAN[3]), -u, 0.42, [51.2, 52.8]);
    }
    let (l, r, b) = (left(KITCHEN[0]), right(KITCHEN[2]), behind(KITCHEN[3]));
    for v in [19.6, 24.4] {
        window(s, l, -v, 0.42, [51.3, 52.9]);
    }
    window(s, r, 25.1, 0.42, [51.3, 52.9]);
    window(s, b, 3.2, 0.42, [51.3, 52.9]);
    let foot = map::ground(at(KITCHEN[2] + 0.4, 21.4)) + 0.04;
    slab(s, CREAM, r, [20.9, 21.95], [foot, foot + 2.2], [0.0, 0.05]);
    slab(s, SHUTTER, r, [21.0, 21.85], [foot, foot + 2.1], [0.05, 0.07]);
}

/// The lines of the clapboards, a brick foot, and a cream board at each corner.
fn boards(s: &mut Scene) {
    for b in BLOCKS.iter() {
        let round = crate::city::world::kit::wound(b.plan.to_vec());
        for (from, to) in edges(&round) {
            let f = Face::new(((from + to) / 2.0).with_y(0.0), outward(from, to));
            let half = from.distance(to) / 2.0;
            clapboards(s, LINE, f, [-half, half], [FLOOR + 0.05, b.top], 0.17);
            slab(
                s,
                BRICK,
                f,
                [-half - 0.02, half + 0.02],
                [b.foot, FLOOR - 0.2],
                [0.0, 0.02],
            );
            slab(
                s,
                CREAM,
                f,
                [-half - 0.04, half + 0.04],
                [FLOOR - 0.2, FLOOR + 0.04],
                [0.0, 0.04],
            );
            for u in [-half, half - 0.13] {
                slab(s, CREAM, f, [u, u + 0.13], [FLOOR + 0.04, b.top], [0.0, 0.03]);
            }
            slab(s, CREAM, f, [-half, half], [b.top - 0.3, b.top], [0.0, 0.035]);
        }
    }
}

/// A square of red and blue glass with a cross from corner to corner, under a carved half round.
fn coloured(s: &mut Scene, f: Face) {
    let (u, half, low, high) = (1.5, 0.62, 58.45, 59.69);
    let mut frame = vec![[u - half - 0.17, low - 0.15]];
    frame.extend(arch(u, half + 0.17, high + 0.05, 0.5, 12));
    frame.push([u + half + 0.17, low - 0.15]);
    frame.reverse();
    prism(s, CREAM, f, &frame, [0.0, 0.05]);
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.24, u + half + 0.24],
        [low - 0.24, low - 0.15],
        [0.0, 0.12],
    );
    for (way, r) in [(-1.0, 0.09), (1.0, 0.09), (0.0, 0.06)] {
        ring(s, SHADE, f, [u + way * 0.26, high + 0.2], r - 0.03, r, [0.05, 0.07]);
    }
    let (blue, red) = (C(0x263a78), C(0x6e2430));
    slab(s, blue, f, [u - half, u + half], [low, high], [0.05, 0.055]);
    let middle = (low + high) / 2.0;
    for (at, wide, tall) in [
        ([u, high - 0.1], 0.24, 0.1),
        ([u, low + 0.1], 0.24, 0.1),
        ([u - half + 0.1, middle], 0.1, 0.24),
        ([u + half - 0.1, middle], 0.1, 0.24),
    ] {
        panel(
            s,
            red,
            f,
            [at[0] - wide, at[0] + wide],
            [at[1] - tall, at[1] + tall],
            0.06,
        );
    }
    for r in [0.2, 0.42] {
        for way in [-1.0, 1.0] {
            slab(
                s,
                CREAM,
                f,
                [u - r, u + r],
                [middle + way * r - 0.012, middle + way * r + 0.012],
                [0.055, 0.068],
            );
            slab(
                s,
                CREAM,
                f,
                [u + way * r - 0.012, u + way * r + 0.012],
                [middle - r, middle + r],
                [0.055, 0.069],
            );
        }
    }
    bar(s, CREAM, f, [u - half, low], [u + half, high], 0.04, [0.055, 0.074]);
    bar(s, CREAM, f, [u - half, high], [u + half, low], 0.04, [0.055, 0.075]);
}

/// Two doors of dark wood, each with two tall panes, under a shelf on small brackets.
fn entrance(s: &mut Scene, f: Face) {
    let u = 1.5;
    slab(s, CREAM, f, [u - 1.02, u + 1.02], [FLOOR, 53.1], [0.0, 0.04]);
    slab(s, CREAM, f, [u - 1.15, u + 1.15], [53.1, 53.22], [0.0, 0.2]);
    let (wood, dark) = (C(0x4a2c22), C(0x35201a));
    for way in [-1.0, 1.0] {
        slab(
            s,
            CREAM,
            f,
            [u + way * 0.92 - 0.06, u + way * 0.92 + 0.06],
            [52.85, 53.1],
            [0.04, 0.14],
        );
        let m = u + way * 0.41;
        slab(s, wood, f, [m - 0.395, m + 0.395], [FLOOR + 0.02, 52.8], [0.04, 0.06]);
        for x in [m - 0.17, m + 0.17] {
            panel(s, M(Mat::Glass), f, [x - 0.11, x + 0.11], [51.35, 52.6], 0.065);
            slab(s, wood, f, [x - 0.11, x + 0.11], [52.17, 52.2], [0.06, 0.07]);
        }
        for v in [[50.55, 50.85], [50.93, 51.23]] {
            slab(s, dark, f, [m - 0.29, m + 0.29], v, [0.06, 0.066]);
        }
    }
    slab(s, M(Mat::Metal), f, [u + 0.05, u + 0.1], [51.24, 51.4], [0.06, 0.08]);
    // A letter box and the number.
    slab(s, M(Mat::Charcoal), f, [0.08, 0.3], [51.5, 51.85], [0.0, 0.07]);
    slab(s, CREAM, f, [0.06, 0.32], [52.1, 52.25], [0.0, 0.03]);
}
