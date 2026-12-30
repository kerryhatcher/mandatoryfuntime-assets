//! The front on First Street, and the tower.

use super::*;

/// The heights of the shops' heads, the row of stone over them, and the great cornice.
const SHOPS: Levels = Levels {
    foot: 6.35,
    sill: 7.4,
    bar: 9.55,
    head: 10.7,
};
const CORNICE: [f32; 2] = [20.3, 21.7];
/// Half of the white doorway.
const SURROUND: f32 = 1.58;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let third: Vec<Gap> = [-10.6, -4.5, 4.5, 10.6]
        .iter()
        .flat_map(|m| [-1.15, 0.0, 1.15].map(|d| Gap::new(MIDDLE + m + d, 0.34, [16.8, 19.3], 0.12)))
        .chain([-0.8, 0.0, 0.8].map(|d| Gap::new(MIDDLE + d, 0.27, [16.8, 19.3], 0.12)))
        .collect();
    let second: Vec<Gap> = [-12.3, -10.45, -8.6, -6.35, -4.5, -2.7, 2.7, 4.5, 6.35, 8.6, 10.45, 12.3]
        .map(|d| Gap::new(MIDDLE + d, 0.51, [12.05, 15.15], 0.16))
        .into_iter()
        .chain([-0.56, 0.56].map(|d| Gap::new(MIDDLE + d, 0.5, [12.6, 15.15], 0.06)))
        .collect();
    let all: Vec<_> = third.iter().chain(&second).copied().collect();
    brickwork(s, BRICK, f, [0.0, WIDE - 0.4], [11.75, CORNICE[0] + 0.1], 0.3, &all);
    for g in &all {
        casing(s, CREAM, f, g, 0.07);
        glazed(
            s,
            f,
            g,
            0.14,
            Sash {
                frame: SASH,
                glass: GLASS,
                panes: [if g.half > 0.4 { 2 } else { 1 }, 1],
                blind: (g.foot > 16.0).then_some((C(0xe9e7df), 0.45)),
            },
        );
        hood(
            s,
            BRICK_DARK,
            f,
            &Gap {
                half: g.half + 0.08,
                ..*g
            },
            0.24,
            0.05,
            0.05,
        );
    }
    // Small coloured panes over the windows of the hall's floor.
    for g in &second {
        let glass = [C(0x4e6f6d), C(0x7a4a3f), C(0x5b5378), C(0x8a7b46)];
        let (a, b) = (g.u - g.half + 0.07, g.u + g.half - 0.07);
        for i in 0..5 {
            for k in 0..3 {
                let (w, y) = ((b - a) / 5.0, 14.46 + 0.17 * k as f32);
                slab(
                    s,
                    glass[(i * 3 + k * 2) % 4],
                    f,
                    [a + w * i as f32 + 0.01, a + w * (i + 1) as f32 - 0.01],
                    [y, y + 0.15],
                    [-0.14, -0.075],
                );
            }
        }
        slab(
            s,
            CREAM,
            f,
            [g.u - g.half, g.u + g.half],
            [14.36, 14.45],
            [-0.14, -0.05],
        );
    }
    for m in [-10.6, -4.5, 0.0, 4.5, 10.6] {
        let half = if m == 0.0 { 1.2 } else { 1.66 };
        slab(
            s,
            STONE,
            f,
            [MIDDLE + m - half, MIDDLE + m + half],
            [16.62, 16.8],
            [0.0, 0.1],
        );
    }
    for [a, b] in [[0.0, MIDDLE - 1.65], [MIDDLE + 1.65, WIDE - 1.6]] {
        slab(s, STONE, f, [a, b], [11.85, 12.05], [0.0, 0.1]);
        // Rows of bricks that stand out, over and under the upper windows.
        for (y, tall) in [(16.2, 0.22), (19.85, 0.35)] {
            let count = ((b - a) / 0.42) as usize;
            for i in 0..count {
                let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
                slab(s, BRICK_DARK, f, [u - 0.1, u + 0.1], [y, y + tall], [0.0, 0.06]);
            }
            slab(s, BRICK_DARK, f, [a, b], [y + tall, y + tall + 0.08], [0.0, 0.07]);
        }
    }
    middle_bay(s, f);
    great_cornice(s, f);
    shops(s, f);
    doorway(s, f);
    tower(s);
}

/// The piers of the middle with their squares of clay, the crest over it with its year, and the balcony over the door.
fn middle_bay(s: &mut Scene, f: Face) {
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * 1.75;
        slab(s, BRICK, f, [u - 0.36, u + 0.36], [12.1, 20.2], [0.0, 0.11]);
        for y in [13.7, 17.85] {
            prism(
                s,
                BRICK_DARK,
                f,
                &[[u - 0.27, y], [u, y - 0.27], [u + 0.27, y], [u, y + 0.27]],
                [0.11, 0.135],
            );
            disc(s, CLAY, f, [u, y], 0.1, 0.14);
        }
        slab(s, STONE, f, [u - 0.16, u + 0.16], [19.85, 20.25], [0.11, 0.24]);
        disc(s, STONE, f, [u, 16.7], 0.14, 0.13);
        // The clay heads beside the doorway's top, and the stone lanterns over them.
        let u = MIDDLE + way * 1.38;
        slab(s, CLAY, f, [u - 0.3, u + 0.3], [11.8, 12.4], [0.0, 0.42]);
        disc(s, C(0x8a3d25), f, [u, 12.1], 0.22, 0.43);
        disc(s, CLAY, f, [u, 12.12], 0.13, 0.445);
        slab(s, C(0x7d7a74), f, [u - 0.24, u + 0.24], [12.4, 12.8], [0.0, 0.36]);
        slab(s, STONE, f, [u - 0.31, u + 0.31], [12.8, 12.95], [0.0, 0.43]);
    }
    slab(s, STONE, f, [MIDDLE - 1.06, MIDDLE + 1.06], [12.42, 12.6], [0.0, 0.14]);
    slab(s, CLAY, f, [MIDDLE - 1.55, MIDDLE + 1.55], [11.55, 11.8], [0.0, 0.3]);
    for i in 0..9 {
        let u = MIDDLE - 0.96 + 0.24 * i as f32;
        slab(s, BRICK_DARK, f, [u - 0.06, u + 0.06], [11.95, 12.25], [0.0, 0.12]);
    }
    for i in 0..14 {
        for k in 0..3 {
            let u = MIDDLE - 1.17 + 0.18 * i as f32;
            slab(
                s,
                C(0x3b1f18),
                f,
                [u - 0.035, u + 0.035],
                [19.72 + 0.12 * k as f32, 19.79 + 0.12 * k as f32],
                [0.0, 0.012],
            );
        }
    }
    // The crest.
    let low = CORNICE[1] - 0.05;
    let (u, d) = (MIDDLE, [-0.3, 0.12]);
    let points = [
        [-2.75, 0.0],
        [2.75, 0.0],
        [2.4, 0.42],
        [2.05, 0.6],
        [1.95, 0.95],
        [1.7, 0.88],
        [0.75, 1.32],
        [0.46, 1.42],
        [0.46, 1.8],
        [-0.46, 1.8],
        [-0.46, 1.42],
        [-0.75, 1.32],
        [-1.7, 0.88],
        [-1.95, 0.95],
        [-2.05, 0.6],
        [-2.4, 0.42],
    ]
    .map(|[x, y]: [f32; 2]| [u + x, low + y]);
    // In upright strips, as its outline is not convex.
    let top = |x: f32| {
        let x = x.abs();
        let line = [
            [0.0, 1.8],
            [0.46, 1.8],
            [0.461, 1.42],
            [0.75, 1.32],
            [1.7, 0.88],
            [1.95, 0.95],
            [2.05, 0.6],
            [2.4, 0.42],
            [2.75, 0.0],
        ];
        line.windows(2).find(|w| x <= w[1][0]).map_or(0.0, |w| {
            w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0])
        })
    };
    let cuts = [
        -2.75_f32, -2.4, -2.05, -1.95, -1.7, -0.75, -0.461, -0.46, 0.46, 0.461, 0.75, 1.7, 1.95, 2.05, 2.4, 2.75,
    ];
    for w in cuts.windows(2).filter(|w| w[1] - w[0] > 0.01) {
        let (a, b) = (w[0] + 0.0001, w[1] - 0.0001);
        prism(
            s,
            CREAM,
            f,
            &[[u + a, low], [u + b, low], [u + b, low + top(b)], [u + a, low + top(a)]],
            d,
        );
    }
    for w in points.windows(2).skip(1) {
        bar(s, BLUE, f, w[0], w[1], 0.11, [-0.32, 0.2]);
    }
    bar(s, BLUE, f, points[15], points[0], 0.11, [-0.32, 0.2]);
    ring(s, C(0xcfc4a2), f, [u, low + 0.12], 0.0, 1.05, [0.12, 0.135]);
    s.letters(Mat::Terracotta, "1884", f.p(u, low + 0.45, 0.15), f.right, f.out, 0.055);
    for (x, y) in [(0.0, 1.55), (-1.78, 0.45), (1.78, 0.45)] {
        ring(s, BLUE, f, [u + x, low + y], 0.13, 0.18, [0.12, 0.17]);
        disc(s, C(0x7a3a2c), f, [u + x, low + y], 0.13, 0.15);
    }
}

fn great_cornice(s: &mut Scene, f: Face) {
    let [low, high] = CORNICE;
    for [a, b] in [[0.0, MIDDLE - 2.15], [MIDDLE + 2.15, WIDE - 1.4]] {
        cornice(
            s,
            f,
            [a, b],
            &Cornice {
                y: [low, high],
                out: 0.62,
                board: CREAM,
                shelf: BLUE,
                brackets: Some((CREAM, 0.68, 0.12)),
                teeth: None,
            },
        );
        let count = ((b - a - 0.12) / 0.68).round() as usize;
        for i in 0..count {
            let u = a + 0.06 + (b - a - 0.12) * (i as f32 + 0.5) / count as f32;
            ring(s, BLUE, f, [u, low + 0.48], 0.11, 0.19, [0.05, 0.09]);
            disc(s, C(0x5a332b), f, [u, low + 0.48], 0.11, 0.07);
        }
    }
    cornice(
        s,
        f,
        [MIDDLE - 2.15, MIDDLE + 2.15],
        &Cornice {
            y: [low, high],
            out: 0.75,
            board: CREAM,
            shelf: BLUE,
            brackets: None,
            teeth: None,
        },
    );
    for i in 0..4 {
        let u = MIDDLE - 1.0 + 0.667 * i as f32;
        slab(
            s,
            C(0x9b5a48),
            f,
            [u - 0.23, u + 0.23],
            [low + 0.28, low + 0.74],
            [0.0, 0.08],
        );
        slab(
            s,
            C(0xb0705c),
            f,
            [u - 0.12, u + 0.12],
            [low + 0.39, low + 0.63],
            [0.0, 0.13],
        );
    }
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * 1.75;
        slab(s, CREAM, f, [u - 0.36, u + 0.36], [low - 0.05, high - 0.3], [0.0, 0.3]);
    }
    // The low wall behind it.
    SITE.cuboid(s, BLUE, [0.0, WIDE - 0.5], [high - 0.04, high + 0.03], [-0.1, 0.36]);
    SITE.cuboid(s, BRICK_DARK, [0.05, WIDE - 0.5], [20.9, high - 0.04], [0.04, 0.34]);
}

fn shops(s: &mut Scene, f: Face) {
    let coat = Coat {
        post: BLUE,
        frame: SASH,
        field: BLUE,
        line: CREAM,
        rim: CREAM,
        glass: C(0x36424a),
    };
    use Bay::{Glass, Pair};
    let rows: [(f32, &[(Bay, f32, f32)]); 4] = [
        (0.6, &[(Glass, 1.9, -0.12), (Pair, 1.7, -0.12), (Glass, 1.9, -0.12)]),
        (6.7, &[(Glass, 2.4, -0.12), (Pair, 1.9, -0.12), (Glass, 2.6, -0.12)]),
        (16.8, &[(Glass, 2.4, -0.12), (Pair, 1.9, -0.12), (Glass, 2.4, -0.12)]),
        (24.1, &[(Glass, 2.1, -0.12), (Pair, 1.7, -0.12), (Glass, 1.8, -0.12)]),
    ];
    for (from, bays) in rows {
        shopfront(s, f, [from, -0.12], SHOPS, coat, bays);
        let wide: f32 = bays.iter().map(|b| b.1).sum();
        slab(s, C(0x20272b), f, [from, from + wide], [6.3, SHOPS.head], [-0.31, -0.2]);
    }
    for u in [0.3, 6.4, 23.8, 30.05] {
        striped(s, f, [u - 0.3, u + 0.3], 10.7);
    }
    // The cream board over the shops.
    for [a, b] in [[0.0, MIDDLE - SURROUND], [MIDDLE + SURROUND, WIDE]] {
        cornice(
            s,
            f,
            [a, b],
            &Cornice {
                y: [10.7, 11.75],
                out: 0.34,
                board: CREAM,
                shelf: CREAM,
                brackets: Some((CREAM, 0.3, 0.1)),
                teeth: None,
            },
        );
        slab(s, BLUE, f, [a, b], [10.68, 10.8], [-0.1, 0.13]);
    }
    let words = |s: &mut Scene, text: &str, u: f32| {
        s.letters(Mat::WhitePaint, text, f.p(u, 10.0, -0.095), f.right, f.out, 0.034)
    };

    words(s, "POPLAR", 18.0);
    words(s, "ARTS", 20.15);

    words(s, "CIRCLE", 22.3);
    // Tubs with clipped bushes beside the door.
    for way in [-1.0, 1.0] {
        let p = SITE.at(MIDDLE + way * 2.0, -0.62);
        lathe(
            s,
            C(0xb99a68),
            [p.x, p.y],
            &[(6.5, 0.27), (7.05, 0.38), (7.1, 0.43), (7.17, 0.43), (7.18, 0.3)],
            14,
            0.0,
        );
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, 7.42, p.y), Vec3::new(0.3, 0.32, 0.3));
    }
}

/// A pier of brick with bands of white stone.
fn striped(s: &mut Scene, f: Face, u: [f32; 2], top: f32) {
    slab(s, BRICK, f, u, [6.0, top], [-0.28, 0.06]);
    for y in [6.9, 7.75, 8.6, 9.45, 10.25] {
        slab(s, STONE, f, [u[0] - 0.005, u[1] + 0.005], [y, y + 0.28], [-0.27, 0.075]);
    }
}

/// The white pointed doorway. Its doors are real ones.
fn doorway(s: &mut Scene, f: Face) {
    let (u, half) = (MIDDLE, 0.76);
    let spring = 9.3;
    for way in [-1.0, 1.0] {
        let (a, b) = (u + way * half, u + way * SURROUND);
        let near = u + way * (half + 0.03);
        striped(s, f, [near.min(b), near.max(b)], spring + 0.05);
        let (c, d) = (u + way * half, u + way * (half + 0.4));
        slab(s, WHITE, f, [c.min(d), c.max(d)], [6.0, spring - 0.35], [-0.12, 0.16]);
        slab(
            s,
            WHITE,
            f,
            [c.min(d) - 0.03, c.max(d) + 0.03],
            [6.0, 6.95],
            [-0.1, 0.21],
        );
        slab(
            s,
            WHITE,
            f,
            [a.min(b) - 0.03, a.max(b) + 0.03],
            [spring - 0.35, spring + 0.05],
            [-0.1, 0.23],
        );
        for k in 0..3 {
            disc(
                s,
                C(0x8a4a3a),
                f,
                [c.min(d) + 0.08 + 0.12 * k as f32, spring - 0.26],
                0.03,
                0.235,
            );
        }
    }
    // The clay field behind the arch.
    let arch_line = |r: f32, top: f32| -> Vec<[f32; 2]> {
        (0..=16)
            .map(|i| {
                let x = -1.0 + i as f32 / 8.0;
                [u + r * x, spring + (top - spring) * (1.0 - x.abs().powf(1.7))]
            })
            .collect()
    };
    let field: Vec<_> = arch_line(SURROUND, spring + 0.02)
        .into_iter()
        .map(|[x, _]| [x, 11.55])
        .collect();
    band(s, CLAY, f, &arch_line(1.3, 11.3), &field, [-0.27, 0.05]);
    band(
        s,
        WHITE,
        f,
        &arch_line(half + 0.02, 10.62),
        &arch_line(1.42, 11.46),
        [-0.26, 0.17],
    );
    band(
        s,
        STONE,
        f,
        &arch_line(half + 0.015, 10.612),
        &arch_line(half + 0.17, 10.78),
        [-0.1, 0.2],
    );
    // Glass over the doors, with a row of small panes round it.
    let mut pane = arch_line(half, 10.6);
    pane.push([u + half, spring - 0.05]);
    pane.push([u - half, spring - 0.05]);
    pane.reverse();
    poly(s, C(0x3b3a30), f, &pane, -0.12);
    band(
        s,
        WHITE,
        f,
        &arch_line(half - 0.18, 10.34),
        &arch_line(half - 0.14, 10.39),
        [-0.12, -0.08],
    );
    slab(s, WHITE, f, [u - half, u + half], [9.13, spring + 0.02], [-0.27, -0.05]);
    for i in 1..16 {
        let (p, q) = (arch_line(half - 0.16, 10.36)[i], arch_line(half, 10.6)[i]);
        bar(s, WHITE, f, p, q, 0.025, [-0.12, -0.085]);
    }
    s.letters(Mat::Charcoal, "484", f.p(u, 9.22, -0.045), f.right, f.out, 0.018);
    // Its name follows the arch.
    let name = "MACON VOLUNTEERS";
    for (i, c) in name.chars().enumerate() {
        let x = -0.72 + 1.44 * i as f32 / (name.len() - 1) as f32;
        let y = spring + (11.04 - spring) * (1.0 - x.abs().powf(1.7));
        if c != ' ' {
            s.letters(
                Mat::PaintGrey,
                &c.to_string(),
                f.p(u + 1.1 * x, y, 0.175),
                f.right,
                f.out,
                0.017,
            );
        }
    }
    slab(s, WHITE, f, [u - 0.36, u + 0.36], [10.72, 10.92], [0.0, 0.205]);
    s.letters(Mat::PaintGrey, "ARMORY", f.p(u, 10.82, 0.21), f.right, f.out, 0.017);
}

/// The round tower. It hangs over the corner of the shops.
fn tower(s: &mut Scene) {
    let p = SITE.at(TOWER[0], TOWER[1]);
    let at = [p.x, p.y];
    let r = 1.95;
    lathe(s, BRICK_DARK, at, &[(10.75, 0.6), (11.3, 1.5), (11.75, r)], 28, 0.0);
    lathe(
        s,
        STONE,
        at,
        &[(11.8, r), (11.82, r + 0.1), (12.0, r + 0.1), (12.02, r)],
        28,
        0.0,
    );
    lathe(s, BRICK, at, &[(11.75, r), (20.2, r)], 28, 0.0);
    lathe(
        s,
        CREAM,
        at,
        &[(20.2, r), (20.22, r + 0.12), (21.2, r + 0.14), (21.25, r + 0.4)],
        28,
        0.0,
    );
    lathe(
        s,
        BLUE,
        at,
        &[(21.25, r + 0.4), (21.4, r + 0.55), (21.6, r + 0.5), (21.72, r + 0.02)],
        28,
        0.0,
    );
    lathe(s, C(0x8a5a48), at, &[(21.7, r), (23.55, r)], 28, 0.0);
    lathe(
        s,
        CREAM,
        at,
        &[
            (23.55, r),
            (23.57, r + 0.1),
            (24.0, r + 0.14),
            (24.05, r + 0.42),
            (24.3, r + 0.42),
            (24.32, r + 0.1),
            (24.95, r + 0.02),
            (24.95, r - 0.2),
            (24.4, r - 0.22),
        ],
        28,
        0.0,
    );
    lathe(s, C(0xc8c4b8), at, &[(24.42, r - 0.2), (24.44, 0.0)], 28, 0.0);
    let round = |angle: f32, out: f32| {
        let way = Vec3::new(angle.cos(), 0.0, angle.sin());
        Face::new(Vec3::new(p.x, 0.0, p.y) + way * out, way)
    };
    for i in 0..18 {
        let f = round(TAU * i as f32 / 18.0, r + 0.02);
        slab(s, CREAM, f, [-0.2, 0.2], [24.93, 25.5], [-0.22, 0.0]);
        slab(s, BLUE, f, [-0.22, 0.22], [25.5, 25.58], [-0.24, 0.02]);
    }
    for i in 0..36 {
        let f = round(TAU * i as f32 / 36.0, r + 0.12);
        slab(s, BLUE, f, [-0.06, 0.06], [23.66, 23.78], [0.0, 0.035]);
        slab(s, CREAM, f, [-0.07, 0.07], [20.35, 21.2], [0.0, 0.16]);
    }
    // Windows: a quarter turn is to the south, a half to the west.
    for half_turns in [0.44, 0.62, 0.8, 0.98] {
        let f = round(half_turns * TAU / 2.0, r - 0.02);
        for [low, high] in [[12.3, 15.0], [16.9, 19.3], [22.0, 23.3]] {
            let half = if low > 20.0 { 0.24 } else { 0.31 };
            slab(
                s,
                CREAM,
                f,
                [-half - 0.09, half + 0.09],
                [low - 0.09, high + 0.09],
                [-0.1, 0.05],
            );
            slab(s, GLASS, f, [-half, half], [low, high], [-0.1, 0.06]);
            slab(
                s,
                CREAM,
                f,
                [-half, half],
                [(low + high) / 2.0 - 0.03, (low + high) / 2.0 + 0.03],
                [-0.1, 0.075],
            );
        }
    }
}
