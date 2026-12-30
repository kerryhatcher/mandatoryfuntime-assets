//! The outer walls with their openings, and the windows in them.

use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    East,
    North,
    South,
    West,
}

struct Window {
    side: Side,
    /// Its middle: `u` on the east and west sides, `v` on the others.
    at: f32,
    upper: bool,
    /// Whether one can see through it. The others are covered inside.
    open: bool,
}

const HALF: f32 = 0.62;
/// The doors on Fifth Street: the middle, half the width, and the head of each.
pub const DOORS: [[f32; 3]; 2] = [[3.38, 1.0, -4.95], [-6.79, 0.55, -4.95]];
/// The middles of the seven bays of the east side.
const BAYS: [f32; 7] = [10.16, 6.77, 3.38, -0.01, -3.4, -6.79, -10.18];
const SOUTH_BAYS: [f32; 8] = [1.9, 5.2, 8.5, 11.8, 16.0, 19.9, 23.8, 27.7];
const NORTH_BAYS: [f32; 5] = [1.7, 5.6, 9.5, 17.3, 21.2];
const WEST_BAYS: [f32; 4] = [3.6, -0.9, -5.2, -9.5];

fn heights(upper: bool) -> [f32; 2] {
    if upper { [-2.05, 0.1] } else { [-6.65, -4.3] }
}

fn all() -> Vec<Window> {
    let mut all = Vec::new();
    let mut add = |side, at, upper, open| all.push(Window { side, at, upper, open });
    for at in BAYS {
        add(Side::East, at, true, true);
        if !DOORS.iter().any(|d| d[0] == at) {
            add(Side::East, at, false, true);
        }
    }
    for at in SOUTH_BAYS {
        // The studio is behind the upper ones past the middle.
        add(Side::South, at, true, at < MIDDLE);
        add(Side::South, at, false, true);
    }
    for at in NORTH_BAYS {
        add(Side::North, at, true, true);
    }
    for (i, at) in WEST_BAYS.into_iter().enumerate() {
        add(Side::West, at, true, false);
        add(Side::West, at, false, i > 0);
    }
    all
}

fn face(side: Side) -> Face {
    match side {
        Side::East => SITE.facing(0.0),
        Side::North => SITE.right(NORTH),
        Side::South => SITE.left(SOUTH),
        Side::West => SITE.behind(WEST),
    }
}

/// How far along its face a place is.
fn along(side: Side, at: f32) -> f32 {
    if matches!(side, Side::South | Side::West) {
        -at
    } else {
        at
    }
}

pub fn build(m: &mut Model) {
    let all = all();
    let half = THICK / 2.0;
    let holes = |side: Side, from: f32| {
        let mut holes: Vec<[f32; 4]> = all
            .iter()
            .filter(|w| w.side == side && w.open)
            .map(|w| {
                [
                    w.at - HALF - from,
                    w.at + HALF - from,
                    heights(w.upper)[0],
                    heights(w.upper)[1],
                ]
            })
            .collect();
        if side == Side::East {
            holes.extend(DOORS.map(|[u, half, head]| [u - half - from, u + half - from, FLOOR - 0.06, head]));
        }
        holes
    };
    let lines = [
        (Side::East, [SOUTH, half], [NORTH, half], SOUTH),
        (Side::South, [SOUTH + half, THICK], [SOUTH + half, INNER[2]], THICK),
        (Side::North, [NORTH - half, THICK], [NORTH - half, CUT[0][1]], THICK),
        (Side::West, [SOUTH, WEST - half], [CUT[1][0], WEST - half], SOUTH),
    ];
    for (side, a, b, from) in lines {
        m.wall(
            Mat::RedBrick,
            SITE.at(a[0], a[1]),
            SITE.at(b[0], b[1]),
            THICK,
            FOOT,
            EAVES,
            &holes(side, from),
        );
    }
    m.wall(
        Mat::RedBrick,
        SITE.at(CUT[0][0] - 0.16, CUT[0][1] - 0.13),
        SITE.at(CUT[1][0] - 0.16, CUT[1][1] - 0.13),
        THICK,
        FOOT,
        EAVES,
        &[],
    );
    for w in all.iter().filter(|w| w.open) {
        let (a, b) = (w.at - HALF, w.at + HALF);
        let plan = match w.side {
            Side::East => [a, 0.08, b, 0.1],
            Side::West => [a, WEST - 0.1, b, WEST - 0.08],
            Side::South => [SOUTH + 0.08, a, SOUTH + 0.1, b],
            Side::North => [NORTH - 0.1, a, NORTH - 0.08, b],
        };
        firm(m, Mat::ClearGlass, plan, heights(w.upper));
    }
}

pub fn draw(s: &mut Scene) {
    for w in all() {
        let f = face(w.side);
        let u = along(w.side, w.at);
        let [low, high] = heights(w.upper);
        let back = if w.open { -0.12 } else { 0.0 };
        for x in [[u - HALF - 0.1, u - HALF + 0.03], [u + HALF - 0.03, u + HALF + 0.1]] {
            slab(s, CREAM, f, x, [low, high + 0.1], [back, 0.05]);
        }
        slab(
            s,
            CREAM,
            f,
            [u - HALF + 0.03, u + HALF - 0.03],
            [high - 0.03, high + 0.1],
            [back, 0.05],
        );
        slab(
            s,
            CREAM,
            f,
            [u - HALF - 0.14, u + HALF + 0.14],
            [low - 0.08, low + 0.03],
            [back, 0.1],
        );
        if !w.open {
            panel(s, M(Mat::Glass), f, [u - HALF, u + HALF], [low, high], 0.02);
        }
        let deep = if w.open { [-0.075, -0.035] } else { [0.021, 0.045] };
        let rows = if w.upper { 5 } else { 4 };
        for i in 1..4 {
            let x = u - HALF + i as f32 * HALF / 2.0;
            slab(s, CREAM, f, [x - 0.012, x + 0.012], [low + 0.03, high - 0.03], deep);
        }
        for i in 1..rows {
            let y = low + (high - low) * i as f32 / rows as f32;
            slab(
                s,
                CREAM,
                f,
                [u - HALF + 0.03, u + HALF - 0.03],
                [y - 0.012, y + 0.012],
                [deep[0] + 0.004, deep[1] - 0.004],
            );
        }
        low_arch(s, f, u, high + 0.1);
        // The wide arch of an old doorway shows round one of the upper windows.
        if w.side == Side::East && w.upper && w.at == DOORS[0][0] {
            band(
                s,
                BRICK,
                f,
                &arch(u, 1.1, high - 0.62, 1.1, 14),
                &arch(u, 1.36, high - 0.62, 1.36, 14),
                [0.0, 0.04],
            );
        }
    }
    for [u, half, head] in DOORS {
        let f = face(Side::East);
        for x in [[u - half - 0.09, u - half + 0.02], [u + half - 0.02, u + half + 0.09]] {
            slab(s, C(0x26416b), f, x, [FLOOR, head + 0.09], [-0.1, 0.05]);
        }
        slab(
            s,
            C(0x26416b),
            f,
            [u - half + 0.02, u + half - 0.02],
            [head - 0.02, head + 0.09],
            [-0.1, 0.05],
        );
        band(
            s,
            BRICK,
            f,
            &arch(u, half + 0.12, head + 0.1, half * 0.75, 12),
            &arch(u, half + 0.36, head + 0.1, half * 0.75 + 0.24, 12),
            [0.0, 0.05],
        );
    }
}

/// A painted board under two rows of bricks on end.
fn low_arch(s: &mut Scene, f: Face, u: f32, y: f32) {
    let (inner, outer) = (arch(u, HALF + 0.1, y, 0.2, 8), arch(u, HALF + 0.32, y, 0.43, 8));
    poly(s, CREAM, f, &inner, 0.03);
    band(s, BRICK, f, &inner, &outer, [0.0, 0.06]);
}
