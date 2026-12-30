//! The front on Poplar Street, the other walls and the roof.

use super::*;

const BRICK: Ink = C(0x8c4b3b);
const DARK: Ink = C(0x74392d);
const STONE: Ink = C(0x9c8f7d);
const WOOD: Ink = C(0x2f3d3a);
const TRIM: Ink = C(0x3a4a46);
const GLASS: Ink = C(0x46525a);
const FRAME: Ink = C(0xc9c6bc);
const ROOF: Ink = C(0xd0cec6);
const TOP: f32 = 12.05;
/// The great stone over the shop front, from its foot to its top.
const LINTEL: [f32; 2] = [5.02, 5.46];
/// The brick piers of the shop front, and between them the door 619, a window, the door 617 and a window.
const PIERS: [[f32; 2]; 5] = [[0.0, 0.72], [1.74, 2.89], [4.1, 4.58], [5.61, 6.09], [7.3, WIDE]];
/// How far back the doors and the glass stand.
pub const BACK: f32 = 0.6;
const HEAD: f32 = 3.74;

pub fn door() -> Door {
    Door {
        id: "poplar_617_shop",
        label: "617 Poplar",
        hinge: SITE.p3(5.56, FLOOR, BACK),
        along: -SITE.0.u,
        into: -SITE.0.v,
        width: 0.93,
        height: 2.13,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    upper(s, f);
    shop_front(s);
    let paints = Paints {
        brick: C(0x81503f),
        cap: C(0xb5b4ae),
        roof: ROOF,
        frame: FRAME,
        glass: GLASS,
    };
    // Two windows behind on the ground floor and three upstairs.
    let windows: Vec<_> = [
        (2.29, 0.58, [3.4, 5.48]),
        (6.47, 0.53, [3.4, 5.48]),
        (1.97, 0.53, [6.95, 9.05]),
        (4.14, 0.53, [6.95, 9.05]),
        (7.04, 0.55, [6.95, 9.05]),
    ]
    .map(|(u, half, y)| Gap::new(-u, half, y, 0.0))
    .into();
    ROW.draw(s, &SITE, &paints, TOP - 0.05, &windows);
    let b = SITE.behind(REAR);
    for w in &windows {
        slab(
            s,
            STONE,
            b,
            [w.u - w.half - 0.06, w.u + w.half + 0.06],
            [w.top(), w.top() + 0.22],
            [0.0, 0.03],
        );
    }
    // A pipe for the rain at the corner of the car park.
    slab(s, C(0x8f8d86), b, [-0.42, -0.32], [1.7, 9.4], [0.0, 0.1]);
    slab(s, C(0x8f8d86), b, [-4.6, -0.32], [9.4, 9.5], [0.0, 0.1]);
    slab(s, C(0x8f8d86), b, [-4.75, -4.45], [9.5, 9.95], [0.0, 0.2]);
    // Boxes of meters on the wall to the car park.
    let l = SITE.left(0.0);
    for v in [8.2, 8.55, 10.1] {
        slab(s, C(0x7f8483), l, [-v - 0.12, -v + 0.12], [2.7, 3.15], [0.0, 0.16]);
        slab(s, C(0x7f8483), l, [-v - 0.025, -v + 0.025], [3.15, 6.0], [0.0, 0.05]);
    }
}

/// Brick with four windows between stone lintels and sills, and three round vents under the top.
fn upper(s: &mut Scene, f: Face) {
    let windows =
        [(1.21, 0.53), (3.63, 0.52), (5.04, 0.53), (7.46, 0.54)].map(|(u, half)| Gap::new(u, half, [6.97, 9.05], 0.0));
    brickwork(s, BRICK, f, [0.0, WIDE], [LINTEL[1], TOP - 0.06], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.13,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [2, 2],
                blind: None,
            },
        );
        slab(s, STONE, f, [w.u - w.half, w.u + w.half], [9.05, 9.31], [0.0, 0.05]);
        slab(s, STONE, f, [w.u - w.half, w.u + w.half], [6.73, 6.97], [0.0, 0.06]);
    }
    // Rows of teeth: beside the sills, over the lintels, and two over the piers.
    let mut teeth = |[a, b]: [f32; 2], [low, high]: [f32; 2]| {
        let count = ((b - a) / 0.16).round() as usize;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            slab(s, DARK, f, [u - 0.045, u + 0.045], [low, high], [0.0, 0.035]);
        }
    };
    for part in [[0.42, 0.68], [1.74, 3.11], [4.15, 4.51], [5.57, 6.92], [8.0, 8.28]] {
        teeth(part, [6.78, 6.93]);
    }
    for part in [[0.44, 2.1], [2.74, 5.93], [6.55, WIDE]] {
        teeth(part, [10.3, 10.47]);
        teeth(part, [11.54, 11.68]);
    }
    slab(s, BRICK, f, [0.41, WIDE], [9.43, 9.55], [0.0, 0.06]);
    slab(s, BRICK, f, [0.0, WIDE], [11.7, TOP - 0.06], [0.0, 0.07]);
    slab(s, C(0x8f8a80), f, [-0.03, WIDE], [TOP - 0.06, TOP], [-0.34, 0.1]);
    for u in [[0.0, 0.41], [2.1, 2.74], [5.93, 6.55]] {
        slab(s, BRICK, f, u, [9.55, 11.7], [0.0, 0.1]);
    }
    for u in [1.21, 4.34, 7.45] {
        ring(s, DARK, f, [u, 11.0], 0.33, 0.43, [0.0, 0.04]);
        disc(s, C(0x2a2624), f, [u, 11.0], 0.33, 0.012);
        for i in 0..5 {
            let x = (i as f32 - 2.0) * 0.11;
            let half = (0.31_f32.powi(2) - x * x).sqrt();
            slab(
                s,
                C(0x4a4440),
                f,
                [u + x - 0.012, u + x + 0.012],
                [11.0 - half, 11.0 + half],
                [0.012, 0.022],
            );
        }
    }
}

fn shop_front(s: &mut Scene) {
    SITE.cuboid(s, STONE, [0.0, WIDE], LINTEL, [-0.02, INNER[0]]);
    for [a, b] in PIERS {
        SITE.cuboid(s, BRICK, [a, b], [FOOT, LINTEL[0]], [0.0, INNER[0]]);
        for i in 0..26 {
            let y = 1.72 + 0.126 * i as f32;
            slab(s, DARK, SITE.facing(0.0), [a, b], [y, y + 0.012], [0.0, 0.003]);
        }
    }
    let f = SITE.facing(BACK);
    // The windows, each over a wooden panel.
    for [a, b] in [[2.89, 4.1], [6.09, 7.3]] {
        slab(s, WOOD, f, [a, b], [FOOT, 2.32], [-0.09, 0.03]);
        for y in [[1.78, 1.82], [2.14, 2.18]] {
            slab(s, TRIM, f, [a + 0.14, b - 0.14], y, [0.03, 0.045]);
        }
        for u in [[a + 0.14, a + 0.18], [b - 0.18, b - 0.14]] {
            slab(s, TRIM, f, u, [1.82, 2.14], [0.03, 0.045]);
        }
        slab(s, WOOD, f, [a, b], [2.32, 2.4], [-0.09, 0.06]);
        glass(s, f, [a, b], [2.4, LINTEL[0]]);
    }
    for (a, b, number) in [(0.72, 1.74, "619"), (4.58, 5.61, "617")] {
        glass(s, f, [a, b], [4.06, LINTEL[0]]);
        slab(s, WOOD, f, [a, b], [HEAD, 4.06], [-0.05, 0.05]);
        s.letters(Mat::Gold, number, f.p((a + b) / 2.0, 3.9, 0.056), f.right, f.out, 0.02);
    }
    for u in [[0.72, 0.76], [1.7, 1.74], [4.58, 4.62], [5.57, 5.61]] {
        slab(s, WOOD, f, u, [FLOOR, HEAD], [-0.05, 0.05]);
    }
    // The floors of the doorways.
    for [a, b] in [[0.72, 1.74], [4.58, 5.61]] {
        SITE.level(
            s,
            C(0x8d877e),
            &[[a, 0.0], [b, 0.0], [b, BACK - 0.06], [a, BACK - 0.06]],
            FLOOR + 0.012,
            true,
        );
    }
}

/// Clear glass in a wooden frame.
fn glass(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [a + 0.05, b - 0.05],
        [low + 0.05, high - 0.05],
        [-0.01, 0.01],
    );
    for u in [[a, a + 0.05], [b - 0.05, b]] {
        slab(s, WOOD, f, u, [low, high], [-0.04, 0.04]);
    }
    for y in [[low, low + 0.05], [high - 0.05, high]] {
        slab(s, WOOD, f, [a + 0.05, b - 0.05], y, [-0.04, 0.04]);
    }
}
