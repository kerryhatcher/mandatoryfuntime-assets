//! The fronts on Third Street and Poplar Street.

use super::*;

/// The heights that go round both: the belt over the ground floor, the pilasters above it, and the cornice.
const BELT: [f32; 2] = [1.12, 1.95];
const CAPITAL: [f32; 2] = [7.6, 8.3];
const CORNICE: [f32; 2] = [10.3, 11.47];
const TOP: f32 = 12.8;
const BAYS: usize = 9;
const BAY: f32 = END / BAYS as f32;

/// What fills an arch on the ground floor of Third Street.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Window,
    Doors,
    Blocked,
}
use Way::*;

/// The arches from the south; the ninth bay is the open corner.
const WAYS: [Way; 8] = [Window, Doors, Doors, Window, Window, Doors, Blocked, Window];

fn middle(bay: usize) -> f32 {
    BAY * (bay as f32 + 0.5)
}

pub fn draw(s: &mut Scene) {
    let (third, poplar) = (SITE.facing(0.0), SITE.right(END));
    // The upper storeys: which windows, how wide, and the pilasters between them.
    let bays: Vec<_> = (0..BAYS).map(|i| (middle(i), 0.92)).collect();
    let pillars: Vec<_> = (0..=BAYS)
        .map(|i| ((BAY * i as f32).clamp(0.45, END - 0.45), 0.42))
        .collect();
    upper(s, third, END, &bays, &pillars);
    upper(
        s,
        poplar,
        WIDE,
        &[(1.6, 0.46), (5.0, 1.5), (8.45, 0.46)],
        &[(0.45, 0.42), (2.68, 0.42), (7.28, 0.42), (9.75, 0.42)],
    );
    // The name, cut in a stone of the parapet.
    slab(s, PALE, poplar, [2.6, 7.4], [11.72, 12.24], [0.0, 0.05]);

    s.letters(
        Mat::Charcoal,
        "J.H.NAPIER BUILDING",
        poplar.p(5.0, 11.98, 0.055),
        poplar.right,
        poplar.out,
        0.038,
    );
    arches(s, third);
    shop(s, poplar);
    corner(s, third, poplar);
    for bay in [0, 7] {
        escape(s, third, middle(bay));
    }
}

fn upper(s: &mut Scene, f: Face, long: f32, windows: &[(f32, f32)], pillars: &[(f32, f32)]) {
    let square = |&(u, half): &(f32, f32)| Gap::new(u, half, [2.28, 4.98], 0.0);
    let round = |&(u, half): &(f32, f32)| {
        let top = 7.83 + half.min(1.5);
        Gap::new(u, half, [6.4, top], half.min(1.5))
    };
    let gaps: Vec<_> = windows.iter().map(square).chain(windows.iter().map(round)).collect();
    brickwork(s, BUFF, f, [0.0, long], [BELT[1] - 0.05, TOP], 0.35, &gaps);
    for w in windows {
        let (low, high) = (square(w), round(w));
        sashes(s, f, &low);
        lights(s, f, &high);
        for g in [&low, &high] {
            slab(
                s,
                CREAM,
                f,
                [g.u - g.half - 0.1, g.u + g.half + 0.1],
                [g.foot - 0.13, g.foot],
                [-0.1, 0.09],
            );
        }
        // A sunk panel between the two.
        let wide = (w.1 * 0.8).max(0.3);
        for y in [[5.4, 5.46], [5.95, 6.01]] {
            slab(s, DARK, f, [w.0 - wide, w.0 + wide], y, [0.0, 0.025]);
        }
        for side in [-1.0, 1.0] {
            let u = w.0 + side * (wide - 0.03);
            slab(s, DARK, f, [u - 0.03, u + 0.03], [5.46, 5.95], [0.0, 0.025]);
        }
    }
    // Arches over the windows, from pilaster to pilaster.
    for pair in pillars.windows(2) {
        let (a, b) = (pair[0].0 + 0.2, pair[1].0 - 0.2);
        let (u, half) = ((a + b) / 2.0, (b - a) / 2.0);
        let ring = |by: f32| arch(u, half - by, CAPITAL[1], (half - by).min(1.95 - by), 16);
        band(s, PALE, f, &ring(0.3), &ring(0.06), [0.0, 0.1]);
        band(s, CREAM, f, &ring(0.06), &ring(0.0), [0.0, 0.14]);
    }
    for &(u, half) in pillars {
        slab(
            s,
            BUFF,
            f,
            [u - half, u + half],
            [BELT[1] + 0.35, CAPITAL[0]],
            [0.0, 0.1],
        );
        slab(
            s,
            PALE,
            f,
            [u - half - 0.04, u + half + 0.04],
            [BELT[1], BELT[1] + 0.35],
            [0.0, 0.14],
        );
        slab(
            s,
            PALE,
            f,
            [u - half - 0.02, u + half + 0.02],
            [CAPITAL[0], CAPITAL[1] - 0.14],
            [0.0, 0.13],
        );
        slab(
            s,
            CREAM,
            f,
            [u - half - 0.07, u + half + 0.07],
            [CAPITAL[1] - 0.14, CAPITAL[1]],
            [0.0, 0.19],
        );
        // Carved leaves, as a row of small blocks, and a shell on top.
        for i in 0..5 {
            let x = u - half + 0.1 + (2.0 * half - 0.2) * i as f32 / 4.0;
            slab(
                s,
                DARK,
                f,
                [x - 0.04, x + 0.04],
                [CAPITAL[0] + 0.12, CAPITAL[1] - 0.24],
                [0.13, 0.155],
            );
        }
        slab(
            s,
            PALE,
            f,
            [u - 0.16, u + 0.16],
            [CAPITAL[1], CAPITAL[1] + 0.22],
            [0.0, 0.17],
        );
    }
    let how = Cornice {
        y: CORNICE,
        out: 0.62,
        board: BUFF,
        shelf: CREAM,
        brackets: Some((BUFF, 0.58, 0.3)),
        teeth: None,
    };
    cornice(s, f, [0.0, long], &how);
    slab(s, DARK, f, [0.0, long], [TOP, TOP + 0.08], [-0.38, 0.04]);
    cornice(
        s,
        f,
        [0.0, long],
        &Cornice {
            y: BELT,
            out: 0.42,
            board: BUFF,
            shelf: CREAM,
            brackets: None,
            teeth: None,
        },
    );
}

/// A tall window of the second storey: a pair of sashes under panes, or a single one if it is narrow.
fn sashes(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b, bar) = (g.u - g.half, g.u + g.half, 4.32);
    slab(s, GLASS, f, [a, b], [g.foot, g.spring], [-0.2, -0.16]);
    for u in [[a, a + 0.08], [b - 0.08, b]] {
        slab(s, CREAM, f, u, [g.foot, g.spring], [-0.15, -0.05]);
    }
    for (y, d) in [
        ([g.foot, g.foot + 0.07], -0.055),
        ([g.spring - 0.08, g.spring], -0.055),
        ([bar - 0.06, bar + 0.06], -0.055),
        ([3.3, 3.36], -0.09),
    ] {
        slab(s, CREAM, f, [a + 0.08, b - 0.08], y, [-0.15, d]);
    }
    let posts: &[f32] = if g.half > 1.3 {
        &[-0.34, 0.34]
    } else if g.half > 0.6 {
        &[0.0]
    } else {
        &[]
    };
    for at in posts {
        let u = g.u + at * 2.0 * g.half;
        slab(
            s,
            CREAM,
            f,
            [u - 0.07, u + 0.07],
            [g.foot + 0.07, g.spring - 0.08],
            [-0.15, -0.045],
        );
    }
}

/// A round-headed window of the top storey: two arched lights under a small round one, or a single light.
fn lights(s: &mut Scene, f: Face, g: &Gap) {
    let shape: Vec<_> = g
        .head(0.0)
        .into_iter()
        .chain([[g.u + g.half, g.foot], [g.u - g.half, g.foot]])
        .collect();
    poly(s, GLASS, f, &shape, -0.16);
    let d = [-0.15, -0.05];
    let edge = g.inset(0.08);
    band(s, CREAM, f, &edge.head(0.0), &g.head(0.0), d);
    for u in [[g.u - g.half, g.u - g.half + 0.08], [g.u + g.half - 0.08, g.u + g.half]] {
        slab(s, CREAM, f, u, [g.foot, g.spring], d);
    }
    slab(
        s,
        CREAM,
        f,
        [g.u - g.half + 0.08, g.u + g.half - 0.08],
        [g.foot, g.foot + 0.07],
        [-0.15, -0.055],
    );
    slab(
        s,
        CREAM,
        f,
        [g.u - g.half + 0.08, g.u + g.half - 0.08],
        [7.2, 7.26],
        [-0.15, -0.09],
    );
    if g.half < 0.6 {
        return;
    }
    slab(
        s,
        CREAM,
        f,
        [g.u - 0.08, g.u + 0.08],
        [g.foot + 0.07, g.spring],
        [-0.15, -0.045],
    );
    let half = g.half / 2.0;
    for side in [-1.0, 1.0] {
        let head = |by: f32| {
            arch(
                g.u + side * half,
                half - 0.04 - by,
                g.spring - 0.1,
                half - 0.04 - by,
                10,
            )
        };
        band(s, CREAM, f, &head(0.09), &head(0.0), [-0.15, -0.06]);
    }
    let r = g.rise * 0.27;
    ring(s, CREAM, f, [g.u, g.top() - 0.1 - r], r - 0.07, r, [-0.15, -0.065]);
}

/// The ground floor on Third Street: banded brick with eight arches.
fn arches(s: &mut Scene, f: Face) {
    let gap = |i: usize| {
        Gap::new(
            middle(i),
            0.95,
            [if WAYS[i] == Window { -2.9 } else { FOOT }, 0.25],
            0.95,
        )
    };
    let gaps: Vec<_> = (0..WAYS.len()).map(gap).collect();
    brickwork(s, BUFF, f, [0.0, PORCH[0]], [FOOT, BELT[0]], 0.35, &gaps);
    for (i, g) in gaps.iter().enumerate() {
        let (a, b) = (g.u - g.half, g.u + g.half);
        let shape: Vec<_> = g.head(0.0).into_iter().chain([[b, g.foot], [a, g.foot]]).collect();
        poly(s, if WAYS[i] == Blocked { PALE } else { GLASS }, f, &shape, -0.2);
        let edge = g.inset(0.09);
        band(s, CREAM, f, &edge.head(0.0), &g.head(0.0), [-0.19, -0.04]);
        for u in [[a, a + 0.09], [b - 0.09, b]] {
            slab(s, CREAM, f, u, [g.foot, g.spring], [-0.19, -0.04]);
        }
        slab(
            s,
            CREAM,
            f,
            [a + 0.09, b - 0.09],
            [g.spring - 0.12, g.spring],
            [-0.19, -0.05],
        );
        match WAYS[i] {
            Window => {
                slab(
                    s,
                    CREAM,
                    f,
                    [a - 0.12, b + 0.12],
                    [g.foot - 0.16, g.foot + 0.02],
                    [-0.19, 0.1],
                );
                for u in [g.u - 0.45, g.u + 0.45] {
                    slab(s, DARK, f, [u - 0.3, u + 0.3], [-3.38, -3.18], [0.0, 0.02]);
                }
            }
            Doors => {
                for side in [-1.0, 1.0] {
                    let (p, q) = (g.u + side * 0.02, g.u + side * 0.84);
                    let (p, q) = (p.min(q), p.max(q));
                    for u in [[p, p + 0.13], [q - 0.13, q]] {
                        slab(s, DARK, f, u, [FOOT, g.spring - 0.13], [-0.19, -0.12]);
                    }
                    for y in [[FOOT, -3.1], [g.spring - 0.3, g.spring - 0.13]] {
                        slab(s, DARK, f, [p + 0.13, q - 0.13], y, [-0.19, -0.13]);
                    }
                    let u = g.u + side * 0.1;
                    slab(s, IRON, f, [u - 0.02, u + 0.02], [-2.6, -2.3], [-0.12, -0.07]);
                }
            }
            Blocked => {
                for u in [g.u - 0.42, g.u + 0.42] {
                    slab(s, BUFF, f, [u - 0.32, u + 0.32], [-2.3, -1.1], [-0.2, -0.16]);
                }
            }
        }
        // Long bricks round the arch, and a carved key.
        for k in 0..9 {
            let turn = std::f32::consts::PI * (0.08 + 0.84 * k as f32 / 8.0);
            let way = [turn.cos(), turn.sin()];
            let out = 1.28 + 0.16 * (k % 2) as f32;
            if k != 4 {
                bar(
                    s,
                    PALE,
                    f,
                    [g.u + way[0] * 1.0, g.spring + way[1] * 1.0],
                    [g.u + way[0] * out, g.spring + way[1] * out],
                    0.24,
                    [0.0, 0.035],
                );
            }
        }
        prism(
            s,
            PALE,
            f,
            &[
                [g.u - 0.13, 0.22],
                [g.u + 0.13, 0.22],
                [g.u + 0.2, 0.98],
                [g.u - 0.2, 0.98],
            ],
            [0.0, 0.14],
        );
    }
    // Bands on the piers between the arches.
    let mut edges = vec![0.0];
    edges.extend(gaps.iter().flat_map(|g| [g.u - g.half - 0.14, g.u + g.half + 0.14]));
    edges.push(PORCH[0]);
    for pair in edges.chunks(2) {
        banded(s, f, [pair[0], pair[1]]);
    }
}

/// Courses that stand out from a pier, with a groove between each two.
fn banded(s: &mut Scene, f: Face, u: [f32; 2]) {
    for i in 0..6 {
        let y = -3.35 + 0.46 * i as f32;
        slab(s, PALE, f, u, [y, y + 0.4], [0.0, 0.035]);
    }
}

/// The shop window on Poplar Street, between piers with carved heads, and a door at the west end.
fn shop(s: &mut Scene, f: Face) {
    let [window, door] = [
        Gap::new(5.15, 1.93, [-3.0, HEAD], 0.0),
        Gap::new(8.7, 0.78, [FOOT, HEAD], 0.0),
    ];
    let gaps = [window, door];
    brickwork(s, BUFF, f, [PORCH[1], WIDE], [FOOT, BELT[0]], 0.35, &gaps);
    for (g, posts, bar) in [(&gaps[0], &[-0.65, 0.65][..], -0.95), (&gaps[1], &[][..], -0.95)] {
        let (a, b) = (g.u - g.half, g.u + g.half);
        slab(s, GLASS, f, [a, b], [g.foot, g.spring], [-0.24, -0.2]);
        for u in [[a, a + 0.09], [b - 0.09, b]] {
            slab(s, CREAM, f, u, [g.foot, g.spring], [-0.19, -0.05]);
        }
        for y in [[g.spring - 0.09, g.spring], [bar - 0.08, bar + 0.08]] {
            slab(s, CREAM, f, [a + 0.09, b - 0.09], y, [-0.19, -0.06]);
        }
        for at in posts {
            slab(
                s,
                CREAM,
                f,
                [g.u + at - 0.05, g.u + at + 0.05],
                [g.foot, g.spring - 0.09],
                [-0.19, -0.055],
            );
        }
    }
    slab(s, CREAM, f, [3.12, 7.18], [-3.13, -2.98], [-0.19, 0.12]);
    slab(s, DARK, f, [3.3, 5.05], [-3.45, -3.22], [0.0, 0.02]);
    slab(s, DARK, f, [5.25, 7.0], [-3.45, -3.22], [0.0, 0.02]);
    // The door: a wide leaf of wood with a pane.
    slab(s, DARK, f, [8.01, 9.39], [FOOT, -1.04], [-0.19, -0.12]);
    slab(s, GLASS, f, [8.35, 9.05], [-2.6, -1.3], [-0.12, -0.11]);
    slab(s, IRON, f, [8.1, 8.14], [-2.6, -2.3], [-0.12, -0.06]);
    for u in [[2.27, 3.2], [7.1, 7.9], [9.5, WIDE - 0.02]] {
        banded(s, f, u);
        slab(s, PALE, f, [u[0], u[1]], [0.3, HEAD - 0.12], [0.0, 0.09]);
        slab(s, CREAM, f, [u[0], u[1]], [HEAD - 0.12, HEAD], [0.0, 0.14]);
        for i in 0..5 {
            let x = u[0] + 0.12 + (u[1] - u[0] - 0.24) * i as f32 / 4.0;
            slab(s, DARK, f, [x - 0.045, x + 0.045], [0.38, HEAD - 0.2], [0.09, 0.115]);
        }
    }
}

/// The open corner: a column under the storeys above, and doors behind it.
fn corner(s: &mut Scene, third: Face, poplar: Face) {
    let [from, deep] = PORCH;
    for (f, u) in [(third, [from, END]), (poplar, [0.0, deep])] {
        slab(s, BUFF, f, u, [HEAD, BELT[0]], [-0.35, 0.0]);
    }
    SITE.level(
        s,
        DARK,
        &[[from, 0.0], [END, 0.0], [END, deep], [from, deep]],
        HEAD + 0.02,
        false,
    );
    let at = SITE.at(END - 0.25, 0.25);
    let bronze = C(0x6a4f3b);
    lathe(
        s,
        bronze,
        [at.x, at.y],
        &[
            (FOOT, 0.23),
            (-3.2, 0.23),
            (-3.15, 0.17),
            (-2.3, 0.17),
            (-2.27, 0.2),
            (-2.2, 0.2),
            (-2.17, 0.16),
            (0.45, 0.14),
            (0.5, 0.19),
            (0.7, 0.2),
            (HEAD, 0.24),
        ],
        16,
        0.0,
    );
    // The wall with the doors, which looks to Poplar Street, and the one beside it.
    let north = SITE.right(from);
    slab(s, BUFF, north, [0.0, 0.62], [FOOT, HEAD], [-0.35, 0.0]);
    slab(s, BUFF, north, [2.1, deep], [FOOT, HEAD], [-0.35, 0.0]);
    slab(s, GLASS, north, [0.62, 2.1], [FOOT, HEAD], [-0.2, -0.16]);
    for u in [[0.62, 0.72], [2.0, 2.1]] {
        slab(s, CREAM, north, u, [FOOT, HEAD], [-0.15, -0.04]);
    }
    for y in [[-1.1, -0.96], [HEAD - 0.1, HEAD - 0.03]] {
        slab(s, CREAM, north, [0.72, 2.0], y, [-0.15, -0.05]);
    }
    for [a, b] in [[0.74, 1.35], [1.37, 1.98]] {
        for u in [[a, a + 0.11], [b - 0.11, b]] {
            slab(s, CREAM, north, u, [FOOT, -1.11], [-0.15, -0.08]);
        }
        for y in [[FOOT, -3.15], [-1.25, -1.11]] {
            slab(s, CREAM, north, [a + 0.11, b - 0.11], y, [-0.15, -0.09]);
        }
    }
    let east = SITE.facing(deep);
    slab(s, BUFF, east, [from + 0.01, END], [FOOT, HEAD], [-0.3, 0.0]);
}

/// An iron fire escape: two landings on brackets, with a stair between them and a ladder below.
fn escape(s: &mut Scene, f: Face, u: f32) {
    let (half, out) = (1.3, 1.05);
    for y in [2.12, 6.2] {
        slab(s, IRON, f, [u - half, u + half], [y - 0.06, y], [0.12, out]);
        for rail in [y + 0.45, y + 0.9] {
            slab(s, IRON, f, [u - half, u + half], [rail, rail + 0.04], [out - 0.04, out]);
            for side in [-1.0, 1.0] {
                let x = u + side * (half - 0.02);
                slab(
                    s,
                    IRON,
                    f,
                    [x - 0.02, x + 0.02],
                    [rail, rail + 0.04],
                    [0.12, out - 0.04],
                );
            }
        }
        for i in 0..5 {
            let x = u - half + 0.02 + (2.0 * half - 0.04) * i as f32 / 4.0;
            slab(
                s,
                IRON,
                f,
                [x - 0.02, x + 0.02],
                [y, y + 0.9],
                [out - 0.045, out + 0.005],
            );
        }
        for i in 0..4 {
            let x = u - half + 0.02 + (2.0 * half - 0.04) * i as f32 / 4.0;
            let next = x + (2.0 * half - 0.04) / 4.0;
            bar(
                s,
                IRON,
                f,
                [x, y + 0.05],
                [next, y + 0.88],
                0.025,
                [out - 0.03, out - 0.01],
            );
            bar(
                s,
                IRON,
                f,
                [next, y + 0.05],
                [x, y + 0.88],
                0.025,
                [out - 0.03, out - 0.01],
            );
        }
        for side in [-1.0, 1.0] {
            let x = u + side * (half - 0.1);
            let across = Face::new(f.p(x, 0.0, 0.0), f.right);
            // Whichever way this face's own axis runs, the wall is at nought.
            let sign = if across.right.dot(f.out) > 0.0 { 1.0 } else { -1.0 };
            bar(
                s,
                IRON,
                across,
                [sign * 0.12, y - 0.8],
                [sign * 0.95, y - 0.08],
                0.04,
                [-0.02, 0.02],
            );
        }
    }
    for d in [0.35, 0.8] {
        bar(
            s,
            IRON,
            f,
            [u - 0.85, 2.12],
            [u + 0.85, 6.14],
            0.09,
            [d - 0.015, d + 0.015],
        );
    }
    for i in 1..14 {
        let part = i as f32 / 14.0;
        let (x, y) = (u - 0.85 + 1.7 * part, 2.12 + 4.02 * part);
        slab(s, IRON, f, [x - 0.1, x + 0.1], [y - 0.015, y + 0.015], [0.366, 0.784]);
    }
    for x in [u - 0.2, u + 0.2] {
        slab(s, IRON, f, [x - 0.02, x + 0.02], [-0.6, 2.05], [0.5, 0.54]);
    }
    for i in 0..8 {
        let y = -0.5 + 0.32 * i as f32;
        slab(s, IRON, f, [u - 0.18, u + 0.18], [y, y + 0.03], [0.505, 0.535]);
    }
}
