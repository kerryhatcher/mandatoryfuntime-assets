//! The fronts on Third Street and Poplar Street.

use super::*;

/// The windows of the upper floors: their middles on Third Street, and on the first part of Poplar Street.
pub const THIRD: [f32; 12] = [
    2.86, 5.25, 7.66, 9.96, 13.4, 15.8, 18.18, 21.5, 23.8, 26.07, 28.35, 30.63,
];
pub const CORNER: [f32; 3] = [2.15, 4.7, 7.35];
pub const HALVES: [f32; 2] = [0.66, 0.87];
/// Their feet and heads on each floor.
pub const ROWS: [[f32; 2]; 2] = [[2.6, 5.85], [7.65, 10.65]];
/// The entrance, from and to.
pub const WAY: [f32; 2] = [14.85, 16.85];
const HEAD: f32 = 0.95;
const SET: f32 = -0.14;
const RISE: f32 = 0.3;
/// Where the arched part of the Poplar Street side ends.
const TURN: f32 = 9.9;
/// The plain windows beyond: their middles, and the heights on each floor.
const PLAIN: [f32; 8] = [11.97, 16.83, 21.6, 26.3, 31.0, 35.6, 40.2, 44.65];
const PLAIN_ROWS: [[f32; 2]; 3] = [[-2.0, 0.7], [2.55, 5.4], [7.3, 10.3]];
const COAT: Coat = Coat {
    post: PAINT,
    frame: PAINT,
    field: PAINT,
    line: C(0x8f8c80),
    rim: PAINT,
    glass: C(0x39444a),
};
const LEDGE: Ink = C(0x7d4a36);
const IRON: Ink = C(0x4a3128);

/// An arched window with white stone at its shoulders and crown.
fn arched(s: &mut Scene, f: Face, w: &Gap, shut: bool) {
    glazed(
        s,
        f,
        w,
        0.14,
        Sash {
            frame: PAINT,
            glass: GLASS,
            panes: [2, 1],
            blind: if shut { Some((BLIND, 0.8)) } else { None },
        },
    );
    hood(s, DARK_BRICK, f, w, 0.42, 0.0, 0.05);
    hood(s, BRICK, f, w, 0.3, 0.0, 0.07);
    let top = w.top();
    prism(
        s,
        WHITE,
        f,
        &[
            [w.u - 0.13, top + 0.01],
            [w.u + 0.13, top + 0.01],
            [w.u + 0.17, top + 0.4],
            [w.u - 0.17, top + 0.4],
        ],
        [0.0, 0.1],
    );
    for side in [-1.0, 1.0] {
        let u = w.u + side * (w.half + 0.17);
        slab(
            s,
            WHITE,
            f,
            [u - 0.16, u + 0.16],
            [w.spring - 0.22, w.spring + 0.2],
            [0.0, 0.09],
        );
    }
}

pub fn draw(s: &mut Scene) {
    third(s);
    poplar(s);
}

fn third(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let windows: Vec<Gap> = ROWS
        .iter()
        .flat_map(|&y| THIRD.iter().map(move |&u| Gap::new(u, HALVES[0], y, RISE)))
        .collect();
    let shops = [[0.5, 10.5], [11.85, 18.9], [20.5, 25.07], [26.6, 31.4]]
        .map(|[a, b]| Gap::new((a + b) / 2.0, (b - a) / 2.0, [FOOT + 0.02, HEAD], 0.0));
    let all: Vec<Gap> = windows.iter().copied().chain(shops).collect();
    brickwork(s, BRICK, f, [0.0, SOUTH], [FOOT, 12.62], 0.3, &all);
    for (i, w) in windows.iter().enumerate() {
        arched(s, f, w, i % 12 > 6);
    }
    stones(s, f, [0.0, SOUTH], &[0.35, 11.7, 19.85, 31.95]);
    corbels(s, f, &[[0.8, 11.3], [12.1, 19.4], [20.3, 31.5]]);
    cornice(
        s,
        f,
        [0.0, SOUTH],
        &Cornice {
            y: [12.65, 14.1],
            out: 0.95,
            board: WHITE,
            shelf: WHITE,
            brackets: Some((WHITE, 0.8, 0.2)),
            teeth: None,
        },
    );
    slab(s, WHITE, f, [0.0, SOUTH], [12.65, 14.05], [-0.3, 0.0]);
    ledge(s, f, [0.02, SOUTH + 0.62]);
    // The shop on the north, the entrance, and the corner shop.
    let y = Levels {
        foot: -3.45,
        sill: -2.45,
        bar: 0.1,
        head: HEAD,
    };
    let door = Levels { bar: -0.85, ..y };
    shopfront(
        s,
        f,
        [0.5, SET],
        y,
        COAT,
        &[(Bay::Glass, 2.4, SET), (Bay::Glass, 2.4, SET)],
    );
    shopfront(s, f, [5.3, SET], door, COAT, &[(Bay::Door, 1.1, SET)]);
    shopfront(
        s,
        f,
        [6.4, SET],
        y,
        COAT,
        &[(Bay::Glass, 2.05, SET), (Bay::Glass, 2.05, SET)],
    );
    shopfront(s, f, [11.85, SET], y, COAT, &[(Bay::Glass, WAY[0] - 11.85, SET)]);
    shopfront(s, f, [WAY[0], SET], door, COAT, &[(Bay::Open, WAY[1] - WAY[0], SET)]);
    shopfront(s, f, [WAY[1], SET], y, COAT, &[(Bay::Glass, 18.9 - WAY[1], SET)]);
    shopfront(s, f, [20.5, SET], door, COAT, &[(Bay::Door, 1.25, SET)]);
    let low = Levels { sill: -2.95, ..y };
    shopfront(s, f, [21.75, SET], low, COAT, &[(Bay::Glass, 25.07 - 21.75, SET)]);
    shopfront(
        s,
        f,
        [26.6, SET],
        low,
        COAT,
        &[(Bay::Glass, 2.4, SET), (Bay::Glass, 2.4, SET)],
    );
    for [a, b] in [[21.75, 25.07], [26.6, 31.4]] {
        slab(s, BRICK, f, [a, b], [FOOT, -3.05], [-0.1, -0.02]);
        slab(s, WHITE, f, [a - 0.1, b + 0.1], [-3.05, -2.92], [-0.1, 0.1]);
    }
    // Piers of rough old brick on white feet.
    for u in [[0.02, 0.48], [10.55, 11.8], [18.95, 19.9]] {
        slab(s, OLD_BRICK, f, u, [-2.75, HEAD], [0.0, 0.06]);
        slab(s, WHITE, f, [u[0] - 0.03, u[1] + 0.03], [FOOT, -2.75], [0.0, 0.1]);
        let m = (u[0] + u[1]) / 2.0;
        slab(s, DARK_BRICK, f, [m - 0.18, m + 0.18], [-2.2, -1.84], [0.06, 0.085]);
    }
    // The sign over the entrance.
    slab(s, C(0x17181a), f, [14.0, 17.7], [0.12, 0.92], [0.0, 0.08]);
    let sign = f.moved(15.85, 0.42, 0.09);
    s.letters(Mat::Trim, "DANNENBERG", sign.at, sign.right, sign.out, 0.05);
    escape(s, f);
}

/// White bands of stone under both rows of windows, with a taller block on each pier.
fn stones(s: &mut Scene, f: Face, [a, b]: [f32; 2], piers: &[f32]) {
    for y in [2.02, 7.05] {
        slab(s, WHITE, f, [a, b], [y, y + 0.56], [0.0, 0.08]);
        for &u in piers {
            slab(
                s,
                WHITE,
                f,
                [(u - 0.45).max(a - 0.05), (u + 0.45).min(b + 0.05)],
                [y - 0.05, y + 0.82],
                [0.0, 0.14],
            );
        }
    }
    for &u in piers {
        // The pier stands out, with a sunk panel.
        for y in [[2.9, 6.9], [7.95, 12.2]] {
            slab(s, BRICK, f, [(u - 0.4).max(a), (u + 0.4).min(b)], y, [0.0, 0.06]);
            slab(
                s,
                DARK_BRICK,
                f,
                [(u - 0.14).max(a), (u + 0.14).min(b)],
                [y[0] + 0.5, y[1] - 0.6],
                [0.0, 0.072],
            );
        }
    }
}

/// A row of little arches of brick under the cornice.
fn corbels(s: &mut Scene, f: Face, runs: &[[f32; 2]]) {
    for &[a, b] in runs {
        let count = ((b - a) / 0.46).round() as usize;
        let step = (b - a) / count as f32;
        for i in 0..count {
            let u = a + step * (i as f32 + 0.5);
            slab(
                s,
                C(0x5c281e),
                f,
                [u - step * 0.32, u + step * 0.32],
                [11.72, 12.08],
                [0.0, 0.015],
            );
            slab(
                s,
                BRICK,
                f,
                [u - step * 0.5, u - step * 0.32],
                [11.6, 12.1],
                [0.0, 0.12],
            );
            slab(
                s,
                BRICK,
                f,
                [u + step * 0.32, u + step * 0.5],
                [11.6, 12.1],
                [0.0, 0.12],
            );
        }
        slab(s, BRICK, f, [a, b], [12.1, 12.3], [0.0, 0.14]);
    }
}

/// The white shelf over the shops, and the sloping tiles on it.
fn ledge(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    slab(s, WHITE, f, [a, b], [HEAD - 0.03, 1.2], [-0.05, 0.34]);
    slab(s, WHITE, f, [a, b], [1.2, 1.4], [0.0, 0.62]);
    let toward = f.p((a + b) / 2.0, 30.0, 1.0);
    sheet3(
        s,
        LEDGE,
        &[
            f.p(a, 2.0, 0.02),
            f.p(b, 2.0, 0.02),
            f.p(b, 1.41, 0.66),
            f.p(a, 1.41, 0.66),
        ],
        toward,
    );
}

/// The fire escape: a landing on each upper floor, and a ladder between them.
fn escape(s: &mut Scene, f: Face) {
    for y in [2.5, 7.55] {
        for i in 0..8 {
            let d = 0.15 + 0.13 * i as f32;
            slab(s, IRON, f, [16.0, 23.0], [y - 0.03, y], [d, d + 0.06]);
        }
        for h in [0.5, 1.0] {
            slab(s, IRON, f, [16.0, 23.0], [y + h, y + h + 0.04], [1.13, 1.17]);
            for u in [16.0, 22.96] {
                slab(s, IRON, f, [u, u + 0.04], [y + h, y + h + 0.04], [0.02, 1.17]);
            }
        }
        for i in 0..5 {
            let u = 16.0 + 1.74 * i as f32;
            slab(s, IRON, f, [u, u + 0.04], [y, y + 1.0], [1.13, 1.17]);
            let side = Face::new(f.p(u + 0.02, 0.0, 0.0), f.right);
            bar(s, IRON, side, [-1.1, y - 0.03], [-0.03, y - 0.75], 0.04, [-0.02, 0.02]);
            if i < 4 {
                for [p, q] in [[0.0, 1.0], [1.0, 0.0]] {
                    bar(s, IRON, f, [u + 0.02, y + p], [u + 1.76, y + q], 0.02, [1.14, 1.16]);
                }
            }
        }
    }
    for d in [0.35, 0.85] {
        bar(s, IRON, f, [21.6, 2.5], [19.4, 7.55], 0.09, [d, d + 0.03]);
    }
    for i in 1..20 {
        let t = i as f32 / 20.0;
        let (u, y) = (21.6 - 2.2 * t, 2.5 + 5.05 * t);
        slab(s, IRON, f, [u - 0.1, u + 0.1], [y - 0.015, y + 0.015], [0.38, 0.85]);
    }
}

fn poplar(s: &mut Scene) {
    let f = SITE.right(SOUTH);
    let windows: Vec<Gap> = ROWS
        .iter()
        .flat_map(|&y| CORNER.iter().map(move |&v| Gap::new(v, HALVES[1], y, RISE)))
        .collect();
    let shop = Gap::new(4.8, 3.75, [FOOT + 0.02, HEAD], 0.0);
    let plain: Vec<Gap> = PLAIN_ROWS
        .iter()
        .flat_map(|&y| PLAIN.iter().map(move |&v| Gap::new(v, 0.58, y, 0.16)))
        .collect();
    let all: Vec<Gap> = windows.iter().copied().chain([shop]).collect();
    brickwork(s, BRICK, f, [0.3, TURN], [FOOT, 12.62], 0.3, &all);
    brickwork(s, OLD_BRICK, f, [TURN, MIDDLE], [FOOT, 12.4], 0.3, &plain);
    for (i, w) in windows.iter().enumerate() {
        arched(s, f, w, i % 2 == 0);
    }
    stones(s, f, [0.31, TURN], &[0.76, 9.4]);
    corbels(s, f, &[[1.3, 8.8]]);
    ledge(s, f, [0.02, TURN - 0.05]);
    let y = Levels {
        foot: -3.75,
        sill: -2.95,
        bar: 0.1,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [1.05, SET],
        y,
        COAT,
        &[(Bay::Glass, 2.5, SET), (Bay::Glass, 2.5, SET), (Bay::Glass, 2.5, SET)],
    );
    slab(s, BRICK, f, [1.05, 8.55], [FOOT, -3.05], [-0.1, -0.02]);
    slab(s, WHITE, f, [0.95, 8.65], [-3.05, -2.92], [-0.1, 0.1]);
    for (i, w) in plain.iter().enumerate() {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: WHITE,
                glass: GLASS,
                panes: [2, 1],
                blind: if i % 5 == 2 { Some((WHITE, 0.5)) } else { None },
            },
        );
        sill(s, WHITE, f, w);
        hood(s, DARK_BRICK, f, w, 0.2, 0.0, 0.02);
    }
    // Courses of brick step out under the coping.
    for i in 0..4 {
        let y = 11.85 + 0.14 * i as f32;
        slab(
            s,
            DARK_BRICK,
            f,
            [TURN + 0.02, MIDDLE - 0.3],
            [y, y + 0.09],
            [0.0, 0.03 + 0.03 * i as f32],
        );
    }
    slab(s, C(0x59605f), f, [0.3, MIDDLE], [12.62, 12.72], [-0.36, 0.06]);
    slab(s, OLD_BRICK, f, [TURN, MIDDLE], [12.4, 12.62], [-0.3, 0.14]);
    // The old name, painted on the brick and faded.
    for (i, c) in "THE DANNENBERG CO.".chars().enumerate().filter(|(_, c)| *c != ' ') {
        let at = f.moved(12.2 + 1.85 * i as f32, 10.98, 0.012);
        s.letters(Mat::Putty, &c.to_string(), at.at, at.right, at.out, 0.15);
    }
    // Shrubs round the corner.
    for (u, v, size) in [
        (27.4, -0.85, 0.8),
        (28.6, -0.9, 0.9),
        (29.9, -0.85, 0.85),
        (31.2, -0.9, 1.0),
    ] {
        outdoors::shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
}
