//! The front on Poplar Street, whose upper half goes on over number 616, and what else is seen from outside.

use super::*;

pub const GREY: Ink = C(0x9a9ba2);
pub const BLACK: Ink = C(0x26272c);
pub const GLASS: Ink = C(0x56646d);
const DARK: Ink = C(0x6d6e77);
const BLUE: Ink = C(0x3b465c);
const CREAM: Ink = C(0xcfc8b4);
const WHITE: Ink = C(0xd3d2cc);
const PANE: Ink = C(0x9db1aa);
const BRICK: Ink = C(0x6d463b);
const ROOF: Ink = C(0xd0cec6);
const IRON: Ink = C(0x17181a);
pub const TOP: f32 = 13.0;
/// Where the shop front ends, under the white band.
const BAND: f32 = 6.2;

/// The grey wall with its windows, the white band under it and the cornice over it, from nought to `wide`. `ends` says
/// how far the ledges go on past each end.
pub fn upper(s: &mut Scene, f: Face, wide: f32, us: [f32; 4], ends: [f32; 2]) {
    let windows = us.map(|u| Gap::new(u, 0.55, [7.8, 10.05], 0.55));
    brickwork(s, GREY, f, [0.0, wide], [BAND, TOP], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: WHITE,
                glass: PANE,
                panes: [1, 2],
                blind: None,
            },
        );
        casing(s, WHITE, f, w, 0.09);
        slab(s, WHITE, f, [w.u - 0.63, w.u + 0.63], [7.72, 7.8], [0.0, 0.06]);
        hood(s, DARK, f, w, 0.42, 0.0, 0.03);
        slab(s, BLUE, f, [w.u - 0.1, w.u + 0.1], [10.02, 10.6], [0.0, 0.08]);
        // A sunk panel over it, edged in the darker grey.
        let (a, b) = (w.u - 0.86, w.u + 0.86);
        for y in [[11.2, 11.26], [11.5, 11.56]] {
            slab(s, DARK, f, [a, b], y, [0.0, 0.02]);
        }
        for u in [[a, a + 0.06], [b - 0.06, b]] {
            slab(s, DARK, f, u, [11.26, 11.5], [0.0, 0.02]);
        }
    }
    for i in [0, 2] {
        let u = (us[i] + us[i + 1]) / 2.0;
        slab(s, IRON, f, [u - 0.1, u + 0.1], [11.2, 11.52], [0.0, 0.015]);
    }
    for (y, d) in [([7.5, 7.56], 0.03), ([10.86, 10.92], 0.03), ([11.02, 11.07], 0.03)] {
        slab(s, GREY, f, [0.0, wide], y, [0.0, d]);
    }
    let (a, b) = (-ends[0], wide + ends[1]);
    let part = |d: f32| [a * d, wide + (b - wide) * d];
    for (y, d, on) in [
        ([BAND, 6.42], 0.05, 0.1),
        ([6.42, 6.86], 0.09, 0.2),
        ([6.86, 6.96], 0.2, 0.5),
        ([6.96, 7.08], 0.3, 0.7),
    ] {
        slab(s, WHITE, f, part(on), y, [0.0, d]);
    }
    // The cornice on its blocks.
    slab(s, CREAM, f, part(0.2), [11.68, 11.8], [0.0, 0.1]);
    let count = (wide / 0.6).round() as usize;
    for i in 0..count {
        let u = wide * (i as f32 + 0.5) / count as f32;
        slab(s, CREAM, f, [u - 0.1, u + 0.1], [11.8, 12.0], [0.0, 0.55]);
    }
    slab(s, CREAM, f, part(0.8), [12.0, 12.09], [-0.02, 0.72]);
    slab(s, CREAM, f, part(1.0), [12.09, 12.2], [-0.02, 0.88]);
    slab(s, IRON, f, part(1.0), [12.2, 12.225], [-0.02, 0.9]);
    slab(
        s,
        IRON,
        f,
        [-0.02, wide + if ends[1] > 0.0 { 0.02 } else { 0.0 }],
        [TOP, TOP + 0.05],
        [-0.34, 0.04],
    );
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    upper(s, f, WIDE, [1.48, 3.55, 6.0, 8.07], [0.4, 0.0]);
    // Piers of grey brick, and the black wooden shop front between them.
    slab(s, GREY, f, [0.0, 0.37], [FOOT, BAND], [-0.3, 0.0]);
    slab(s, DARK, f, [-0.02, 0.39], [FOOT, 2.35], [-0.3, 0.03]);
    slab(s, GREY, f, [8.12, WIDE], [FOOT, BAND], [-0.3, 0.0]);
    let bays = [[0.5, 1.9], [2.35, 3.92], [4.05, 5.54]];
    let mut holes = vec![Gap::new(6.73, 0.8, [FOOT, 5.7], 0.0)];
    for [a, b] in bays {
        for y in [[3.09, 4.72], [4.96, 5.59]] {
            holes.push(Gap::new((a + b) / 2.0, (b - a) / 2.0, y, 0.0));
        }
    }
    brickwork(s, BLACK, f, [0.37, 8.12], [FOOT, BAND], 0.3, &holes);
    for w in &holes[1..] {
        slab(
            s,
            GLASS,
            f,
            [w.u - w.half, w.u + w.half],
            [w.foot, w.top()],
            [-0.2, -0.12],
        );
    }
    for [a, b] in bays {
        for y in [[2.0, 2.06], [2.78, 2.84]] {
            slab(s, C(0x35363c), f, [a, b], y, [0.0, 0.02]);
        }
        for u in [[a, a + 0.06], [b - 0.06, b]] {
            slab(s, C(0x35363c), f, u, [2.06, 2.78], [0.0, 0.02]);
        }
    }
    slab(s, C(0x35363c), f, [0.37, 8.12], [4.8, 4.88], [0.0, 0.06]);
    for u in [2.12, 5.73, 7.83] {
        slab(s, C(0x303137), f, [u - 0.1, u + 0.1], [2.0, 6.1], [0.0, 0.05]);
    }
    // The way in, which stands back.
    let d = 0.95;
    for (g, u) in [(SITE.right(5.93), [0.0, d]), (SITE.left(7.53), [-d, 0.0])] {
        slab(s, BLACK, g, u, [STOOP - 0.1, 4.96], [-0.1, 0.0]);
    }
    let g = SITE.facing(d);
    slab(s, BLACK, g, [5.93, 6.22], [STOOP - 0.1, 4.96], [-0.1, 0.0]);
    slab(s, BLACK, g, [7.24, 7.53], [STOOP - 0.1, 4.96], [-0.1, 0.0]);
    slab(s, BLACK, g, [6.22, 7.24], [4.4, 4.96], [-0.1, 0.0]);
    let wood = C(0x6b4129);
    slab(s, wood, g, [6.24, 7.22], [STOOP + 0.01, 4.38], [-0.08, -0.03]);
    slab(s, GLASS, g, [6.4, 7.06], [2.5, 4.2], [-0.03, -0.02]);
    slab(s, C(0xa7a294), g, [6.29, 6.33], [2.85, 3.15], [-0.03, 0.03]);
    slab(s, BLACK, f, [5.93, 7.53], [4.86, 4.96], [-d, -0.01]);
    slab(s, GLASS, f, [5.93, 7.53], [4.96, 5.7], [-0.2, -0.12]);
    s.letters(Mat::Trim, "612", f.p(6.73, 4.91, 0.012), f.right, f.out, 0.016);

    for (word, u, pixel) in [
        ("RAINFINCH", 3.13, 0.016),
        ("SUNLATCH", 4.8, 0.026),
        ("OAKGLOW", 6.6, 0.032),
    ] {
        s.letters(Mat::Trim, word, f.p(u, 5.28, -0.112), f.right, f.out, pixel);
    }

    s.letters(Mat::Trim, "PANE & PETAL", f.p(4.8, 3.72, -0.112), f.right, f.out, 0.018);
    s.letters(
        Mat::Trim,
        "WINDOWS & DOORS",
        f.p(4.8, 3.42, -0.112),
        f.right,
        f.out,
        0.013,
    );
    // A yellow sun, and bent lamps.
    let sun = f.moved(1.2, 5.28, -0.115);
    ring(s, C(0xc9a63a), sun, [0.0, 0.0], 0.09, 0.14, [0.0, 0.004]);
    for i in 0..14 {
        let (y, x) = (std::f32::consts::TAU * i as f32 / 14.0).sin_cos();
        bar(
            s,
            C(0xc9a63a),
            sun,
            [0.17 * x, 0.17 * y],
            [0.25 * x, 0.25 * y],
            0.025,
            [0.0, 0.004],
        );
    }
    for u in [1.2, 3.13, 4.8, 6.73] {
        lamp(s, f, u);
    }
    // The meters and the vent on the grey pier.
    slab(s, DARK, f, [8.42, 9.2], [5.0, 5.85], [0.0, 0.03]);
    slab(s, C(0x4f5057), f, [8.52, 9.1], [5.1, 5.75], [0.03, 0.04]);
    disc(s, C(0x8b8d92), f, [8.85, 4.75], 0.17, 0.09);
    ring(s, C(0x8b8d92), f, [8.85, 4.75], 0.12, 0.17, [0.0, 0.1]);
    disc(s, C(0x9c2f2b), f, [8.4, 4.8], 0.07, 0.05);
    // The rest: brick on the alley and at the back, a white roof with machines and a red hatch.
    let paints = Paints {
        brick: BRICK,
        cap: ROOF,
        roof: ROOF,
        frame: WHITE,
        glass: GLASS,
    };
    let windows: Vec<_> = [1.8, 4.0, 6.4, 8.2].map(|u| Gap::new(-u, 0.5, [7.6, 9.7], 0.12)).into();
    ROW.draw(s, &SITE, &paints, TOP - 0.05, &windows);
    let b = SITE.behind(REAR);
    slab(s, C(0x5b5148), b, [-5.6, -4.4], [1.2, 3.5], [0.0, 0.05]);
    for (u, v) in [(6.6, 13.2), (6.6, 14.6), (6.8, 16.0), (6.6, 17.4)] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - 0.4, u + 0.4],
            [y - 0.02, y + 0.75],
            [v - 0.38, v + 0.38],
        );
    }
    SITE.cuboid(s, C(0x7d3a30), [9.0, WIDE], [11.6, 12.6], [13.0, 13.8]);
    gate(s);
}

/// A black lamp on a bent arm over a shop front.
fn lamp(s: &mut Scene, f: Face, u: f32) {
    slab(s, IRON, f, [u - 0.015, u + 0.015], [6.02, 6.05], [0.0, 0.42]);
    let p = f.p(u, 0.0, 0.42);
    lathe(s, IRON, [p.x, p.z], &[(5.84, 0.15), (5.92, 0.1), (6.06, 0.03)], 10, 0.0);
}

/// The iron gate over the alley.
fn gate(s: &mut Scene) {
    let f = SITE.facing(0.55);
    let (a, b) = (-1.08, -0.03);
    for y in [1.65, 3.3, 3.5] {
        slab(s, IRON, f, [a, b], [y, y + 0.05], [-0.025, 0.025]);
    }
    for i in 0..=9 {
        let u = a + 0.02 + (b - a - 0.04) * i as f32 / 9.0;
        slab(
            s,
            IRON,
            f,
            [u - 0.011, u + 0.011],
            [1.35, 3.75 + 0.25 * (1.0 - ((i as f32 - 4.5) / 4.5).powi(2))],
            [-0.011, 0.011],
        );
    }
    slab(s, IRON, f, [-0.75, -0.35], [2.95, 3.2], [0.0, 0.03]);
    s.letters(Mat::Trim, "505", f.p(-0.55, 3.08, 0.035), f.right, f.out, 0.016);
}
