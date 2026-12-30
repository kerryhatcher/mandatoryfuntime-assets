//! The front on Poplar Street, the wall on the alley, and what else is seen from outside.

use super::*;

const BRICK: Ink = C(0x8a4030);
const DARK: Ink = C(0x713226);
const CLAY: Ink = C(0xa04f38);
const SIDE: Ink = C(0x7d4334);
const PATCH: Ink = C(0x99503d);
const STONE: Ink = C(0xa39d92);
const ROUGH: Ink = C(0xb5afa4);
const PAINT: Ink = C(0xa9b5bd);
const PALE: Ink = C(0xbcc5cb);
const FRAME: Ink = C(0x7f9ba6);
const GLASS: Ink = C(0x333c42);
const PANE: Ink = C(0x5d6a72);
const ROOF: Ink = C(0xd6d5d0);
const IRON: Ink = C(0x1b1b1d);
pub const TOP: f32 = 14.4;
/// The top of the shop front.
const SHOP: f32 = 8.25;
/// The lamps on the wall to the alley, in from the street.
pub const LAMPS: [f32; 4] = [2.9, 10.7, 18.5, 26.2];

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    shop(s, f);
    brick(s, f);
    let paints = Paints {
        brick: SIDE,
        cap: ROOF,
        roof: ROOF,
        frame: PALE,
        glass: PANE,
    };
    let windows: Vec<_> = [2.4, 6.0, 10.8, 14.4]
        .map(|u| Gap::new(-u, 0.5, [8.6, 10.6], 0.12))
        .into();
    ROW.draw(s, &SITE, &paints, TOP - 0.05, &windows);
    let b = SITE.behind(REAR);
    slab(s, C(0x5b5148), b, [-10.0, -8.2], [2.9, 5.4], [0.0, 0.05]);
    alley(s);
    // The box on the roof at the side of the garden, a hatch, a pipe, and the low ridge along the middle.
    SITE.cuboid(s, C(0xa9a79f), [0.3, 2.6], [12.9, 15.2], [15.1, 17.9]);
    SITE.cuboid(s, C(0xb9b7ae), [6.2, 7.1], [13.2, 13.75], [7.3, 8.1]);
    SITE.cuboid(s, C(0x8f9391), [10.6, 10.8], [13.0, 13.7], [18.2, 18.4]);
    SITE.slope(
        s,
        [ROOF, PALE],
        &[
            [8.35, 14.0, 0.32],
            [8.75, 14.0, 0.32],
            [8.75, 13.3, 20.0],
            [8.35, 13.3, 20.0],
        ],
    );
}

/// Piers of rough stone, with glass between them under a painted beam.
fn shop(s: &mut Scene, f: Face) {
    let piers = [
        [0.0, 0.7],
        [4.6, 5.28],
        [6.5, 7.17],
        [8.45, 9.1],
        [10.26, 10.97],
        [14.12, 14.77],
        [16.3, WIDE],
    ];
    for (n, [a, b]) in piers.into_iter().enumerate() {
        slab(s, STONE, f, [a, b], [FOOT, 7.62], [-0.3, 0.0]);
        for i in 0..13 {
            let y = 2.86 + 0.365 * i as f32;
            let out = [0.05, 0.08, 0.06, 0.1][(i * 3 + n) % 4];
            slab(
                s,
                if (i + n) % 3 == 0 { STONE } else { ROUGH },
                f,
                [a + 0.01, b - 0.01],
                [y, y + 0.33],
                [0.0, out],
            );
        }
        slab(s, PALE, f, [a, b], [7.62, 8.12], [-0.3, 0.13]);
        slab(s, PALE, f, [a, b], [8.12, SHOP], [-0.3, 0.2]);
    }
    for pair in piers.windows(2) {
        let (a, b) = (pair[0][1], pair[1][0]);
        slab(s, PAINT, f, [a, b], [7.6, 8.14], [-0.3, 0.03]);
        slab(s, PALE, f, [a, b], [8.14, SHOP], [-0.3, 0.12]);
        let count = ((b - a) / 0.42).floor().clamp(3.0, 5.0) as usize;
        for i in 0..count {
            disc(
                s,
                C(0x3d5560),
                f,
                [(a + b) / 2.0 + 0.4 * (i as f32 - (count - 1) as f32 / 2.0), 7.87],
                0.05,
                0.035,
            );
        }
    }
    // Windows over low walls of painted brick, and two doors.
    for (a, b, bars) in [
        (0.7, 4.6, &[2.0, 3.3][..]),
        (7.17, 8.45, &[]),
        (10.97, 14.12, &[12.5]),
        (14.77, 16.3, &[]),
    ] {
        slab(s, PAINT, f, [a, b], [FOOT, 4.1], [-0.3, -0.06]);
        for i in 0..8 {
            let y = 3.2 + 0.11 * i as f32;
            slab(s, C(0x98a5ad), f, [a, b], [y, y + 0.012], [-0.06, -0.057]);
        }
        slab(s, FRAME, f, [a, b], [4.1, 4.18], [-0.3, -0.02]);
        glass(s, f, [a, b], [4.18, 7.6], bars, &[6.3]);
    }
    for [a, b] in [[5.28, 6.5], [9.1, 10.26]] {
        slab(s, C(0x9b958a), f, [a, b], [FOOT, 3.55], [-0.3, -0.02]);
        glass(s, f, [a, b], [3.55, 7.6], &[b - 0.12], &[4.65, 5.72, 6.27]);
        slab(s, FRAME, f, [a + 0.05, b - 0.15], [3.55, 3.75], [-0.12, -0.05]);
        slab(s, C(0xb9bdbd), f, [a + 0.12, a + 0.16], [4.45, 4.95], [-0.06, 0.0]);
    }
    let words = |s: &mut Scene, mat, text: &str, u: f32, y: f32, pixel: f32| {
        s.letters(mat, text, f.p(u, y, -0.115), f.right, f.out, pixel)
    };

    // Inside the 1.28 m pane, below the horizontal bar at 6.3 m.
    for (word, y) in [("CLOUD", 6.04), ("CUSHION", 5.8), ("WORKS", 5.56)] {
        words(s, Mat::Trim, word, 7.81, y, 0.022);
    }
    words(s, Mat::Trim, "COMFORT", 7.81, 5.28, 0.016);
    for (text, y) in [("PORCHBIRD", 5.25), ("FURNITURE", 5.0), ("479 SECOND ST", 4.75)] {
        words(s, Mat::Trim, text, 15.53, y, 0.016);
    }
    // Boards that lean behind the glass.
    slab(s, C(0x9a7445), f, [11.1, 11.7], [4.2, 5.5], [-0.125, -0.122]);
    slab(s, C(0x9a7445), f, [15.45, 16.2], [4.2, 4.6], [-0.125, -0.122]);
}

/// Glass between frames, with uprights and rails.
fn glass(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], bars: &[f32], rails: &[f32]) {
    slab(s, GLASS, f, [a, b], [low, high], [-0.2, -0.13]);
    for u in [a + 0.03, b - 0.03].iter().chain(bars) {
        slab(s, FRAME, f, [u - 0.03, u + 0.03], [low, high], [-0.13, -0.06]);
    }
    for y in rails.iter().chain([&(high - 0.03)]) {
        slab(s, FRAME, f, [a + 0.06, b - 0.06], [y - 0.03, y + 0.03], [-0.13, -0.07]);
    }
}

fn brick(s: &mut Scene, f: Face) {
    let round = [
        Gap::new(3.65, 1.22, [8.93, 11.85], 1.1),
        Gap::new(12.55, 1.26, [8.93, 11.85], 1.1),
    ];
    let narrow = [
        Gap::new(8.04, 0.34, [9.18, 11.4], 0.0),
        Gap::new(9.46, 0.34, [9.18, 11.4], 0.0),
    ];
    let all: Vec<_> = round.into_iter().chain(narrow).collect();
    brickwork(s, BRICK, f, [0.0, WIDE], [SHOP, TOP - 0.1], 0.3, &all);
    for w in &all[..2] {
        // A window of three parts, with a pane over the middle one and small panes at its sides.
        poly(
            s,
            PANE,
            f,
            &w.head(0.0)
                .into_iter()
                .chain([[w.u + w.half, w.foot], [w.u - w.half, w.foot]])
                .collect::<Vec<_>>(),
            -0.16,
        );
        let (a, b) = (w.u - w.half, w.u + w.half);
        for u in [w.u - 0.42, w.u + 0.42] {
            slab(s, PAINT, f, [u - 0.07, u + 0.07], [w.foot, 11.72], [-0.16, -0.05]);
        }
        for u in [[a, a + 0.07], [b - 0.07, b]] {
            slab(s, PAINT, f, u, [w.foot, 10.8], [-0.16, -0.05]);
        }
        slab(s, PAINT, f, [a, b], [10.72, 10.88], [-0.16, -0.045]);
        for y in [w.foot + 0.04, 9.85] {
            slab(s, PAINT, f, [a, b], [y - 0.04, y + 0.04], [-0.16, -0.055]);
        }
        slab(s, PAINT, f, [w.u - 0.35, w.u + 0.35], [11.62, 11.72], [-0.16, -0.055]);
        for side in [-1.0, 1.0] {
            let c = w.u + side * 0.8;
            slab(s, PALE, f, [c - 0.3, c + 0.3], [10.88, 11.28], [-0.16, -0.12]);
            for u in [c - 0.1, c + 0.1] {
                slab(s, FRAME, f, [u - 0.01, u + 0.01], [10.88, 11.28], [-0.12, -0.115]);
            }
            slab(s, FRAME, f, [c - 0.3, c + 0.3], [11.07, 11.09], [-0.12, -0.114]);
        }
        casing(s, PAINT, f, w, 0.07);
        // Rough stones round the head, longer at its ends, and a keystone.
        hood(s, ROUGH, f, w, 0.32, 0.25, 0.09);
        slab(s, ROUGH, f, [w.u - 0.18, w.u + 0.18], [11.86, 12.36], [0.0, 0.14]);
        for i in 0..11 {
            let turn = std::f32::consts::PI * (i as f32 + 0.5) / 11.0;
            let (y, x) = turn.sin_cos();
            let at = |r: f32| [w.u + x * (w.half + r), 10.75 + y * (1.1 + r)];
            bar(s, STONE, f, at(0.03), at(0.3), 0.02, [0.09, 0.096]);
        }
    }
    for w in &all[2..] {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: PAINT,
                glass: PANE,
                panes: [1, 2],
                blind: None,
            },
        );
        slab(s, ROUGH, f, [w.u - 0.48, w.u + 0.48], [11.42, 11.62], [0.0, 0.09]);
        slab(s, ROUGH, f, [w.u - 0.48, w.u + 0.48], [9.03, 9.18], [0.0, 0.09]);
    }
    // A row of small bricks at the springing of the arches.
    for [a, b] in [
        [0.75, 2.05],
        [5.25, 6.4],
        [7.3, 7.55],
        [8.55, 8.95],
        [9.95, 10.1],
        [16.2, 16.85],
    ] {
        for i in 0..((b - a) / 0.17) as usize {
            let u = a + 0.05 + 0.17 * i as f32;
            slab(s, DARK, f, [u, u + 0.09], [10.86, 11.04], [0.0, 0.02]);
        }
    }
    // Rows of clay flowers under the cornice of each part, and teeth above them.
    for ([a, b], rows, low) in [
        ([0.75, 6.4], 4, 12.55),
        ([7.28, 10.1], 4, 12.95),
        ([10.87, 14.06], 4, 12.55),
    ] {
        for j in 0..rows {
            let y = low + 0.23 * j as f32;
            slab(s, DARK, f, [a, b], [y - 0.02, y + 0.01], [0.0, 0.035]);
            let count = ((b - a) / 0.24) as usize;
            for i in 0..count {
                let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
                slab(s, CLAY, f, [u - 0.08, u + 0.08], [y + 0.02, y + 0.16], [0.0, 0.05]);
            }
        }
    }
    for [a, b] in [[0.75, 6.4], [10.87, 14.06]] {
        slab(s, BRICK, f, [a, b], [13.56, 13.68], [0.0, 0.04]);
        let count = ((b - a) / 0.2) as usize;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            slab(s, CLAY, f, [u - 0.05, u + 0.05], [13.7, 13.86], [0.0, 0.08]);
        }
        slab(s, BRICK, f, [a, b], [13.86, 14.1], [0.0, 0.11]);
        slab(s, DARK, f, [a, b], [14.1, TOP], [-0.3, 0.16]);
    }
    slab(s, BRICK, f, [14.06, WIDE], [13.95, 14.1], [0.0, 0.05]);
    slab(s, DARK, f, [14.06, WIDE + 0.012], [14.1, TOP], [-0.3, 0.09]);
    // The piers at both sides of the gable, and the one at the end with a round top.
    for (a, b, top) in [(6.43, 7.26, 14.85), (10.13, 10.85, 14.85), (0.0, 0.72, 14.75)] {
        slab(s, BRICK, f, [a, b], [SHOP, 12.5], [0.0, 0.07]);
        slab(s, BRICK, f, [a, b], [12.5, 13.95], [0.0, 0.16]);
        slab(s, DARK, f, [a - 0.03, b + 0.03], [13.95, 14.1], [-0.3, 0.22]);
        slab(s, BRICK, f, [a, b], [14.1, top], [-0.3, 0.16]);
        slab(s, DARK, f, [a - 0.03, b + 0.03], [top, top + 0.1], [-0.33, 0.2]);
        let u = (a + b) / 2.0;
        slab(s, CLAY, f, [u - 0.13, u + 0.13], [13.05, 13.32], [0.16, 0.2]);
        slab(s, DARK, f, [u - 0.12, u + 0.12], [12.2, 12.95], [0.07, 0.2]);
    }
    prism(
        s,
        BRICK,
        f,
        &circle(0.36, 14.85, 0.36, 0.0, std::f32::consts::PI, 10),
        [-0.3, 0.16],
    );
    // The gable, with its plaque.
    let (a, b, mid) = (7.23, 10.16, 8.695);
    slab(s, DARK, f, [a, b], [13.92, 14.12], [-0.3, 0.13]);
    prism(s, BRICK, f, &[[a, 14.12], [b, 14.12], [mid, 15.85]], [-0.3, 0.02]);
    for side in [-1.0, 1.0] {
        let foot = mid + side * 1.45;
        for (drop, wide, out, paint) in [
            (0.05, 0.2, 0.2, DARK),
            (0.24, 0.16, 0.12, BRICK),
            (0.4, 0.12, 0.07, CLAY),
        ] {
            bar(
                s,
                paint,
                f,
                [foot - side * drop * 0.9, 14.2],
                [mid, 15.9 - drop],
                wide,
                [-0.02, out],
            );
        }
    }
    poly(
        s,
        C(0xc9c6bc),
        f,
        &[[mid - 0.72, 14.13], [mid + 0.72, 14.13], [mid, 15.0]],
        0.05,
    );

    s.letters(Mat::Charcoal, PLAQUE, f.p(mid, 14.32, 0.06), f.right, f.out, 0.013);
}

/// The name on the plaque in the gable.

const PLAQUE: &str = "BAYLEAF BEND";

/// The wall on the alley: tall windows with bars, others bricked up, and lamps on a pipe.
fn alley(s: &mut Scene) {
    let f = SITE.right(WIDE);
    slab(s, C(0x8f8a7d), f, [0.02, REAR - 0.02], [FOOT, 3.65], [0.0, 0.05]);
    for (v, half, y) in [
        (2.6, 0.46, [9.45, 11.9]),
        (5.97, 0.46, [9.4, 11.8]),
        (8.82, 0.45, [9.2, 11.5]),
        (11.3, 0.46, [9.0, 11.3]),
    ] {
        let w = Gap::new(v, half, y, 0.1);
        poly(
            s,
            C(0x3b4143),
            f,
            &w.head(0.0)
                .into_iter()
                .chain([[v + half, y[0]], [v - half, y[0]]])
                .collect::<Vec<_>>(),
            0.015,
        );
        hood(s, PATCH, f, &w, 0.2, 0.0, 0.02);
        slab(
            s,
            DARK,
            f,
            [v - half - 0.08, v + half + 0.08],
            [y[0] - 0.12, y[0]],
            [0.0, 0.07],
        );
        for i in 1..4 {
            let u = v - half + 2.0 * half * i as f32 / 4.0;
            slab(s, C(0x565b5a), f, [u - 0.012, u + 0.012], [y[0], y[1]], [0.015, 0.03]);
        }
        for i in 1..6 {
            let h = y[0] + (y[1] - y[0]) * i as f32 / 6.0;
            slab(
                s,
                C(0x565b5a),
                f,
                [v - half, v + half],
                [h - 0.012, h + 0.012],
                [0.015, 0.028],
            );
        }
    }
    for (u, y) in [
        ([8.2, 9.15], [7.05, 7.8]),
        ([12.6, 13.8], [7.0, 7.7]),
        ([15.9, 17.7], [4.7, 7.05]),
        ([20.0, 20.9], [6.6, 7.2]),
        ([23.2, 24.3], [6.4, 7.1]),
    ] {
        slab(s, PATCH, f, u, y, [0.0, 0.012]);
    }
    slab(s, C(0x957061), f, [21.2, 24.5], [8.2, 11.2], [0.0, 0.01]);
    SITE.cuboid(s, SIDE, [WIDE - 0.4, WIDE - 0.02], [13.3, 14.7], [15.7, 16.5]);
    slab(s, C(0x77736b), f, [LAMPS[0], LAMPS[3]], [7.42, 7.46], [0.0, 0.04]);
    for v in LAMPS {
        slab(s, IRON, f, [v - 0.07, v + 0.07], [7.3, 7.6], [0.0, 0.05]);
        slab(s, IRON, f, [v - 0.02, v + 0.02], [7.52, 7.56], [0.05, 0.75]);
        let p: Vec3 = f.p(v, 0.0, 0.75);
        lathe(
            s,
            IRON,
            [p.x, p.z],
            &[(7.0, 0.27), (7.12, 0.2), (7.3, 0.1), (7.54, 0.04)],
            12,
            0.0,
        );
        lathe(
            s,
            C(0xe4dcc0),
            [p.x, p.z],
            &[(6.72, 0.05), (6.8, 0.15), (7.0, 0.17)],
            12,
            0.0,
        );
    }
}
