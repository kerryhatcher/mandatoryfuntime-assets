//! The front on Poplar Street, and what else is seen from outside.

use super::*;

const BRICK: Ink = C(0x8b352c);
const LINE: Ink = C(0x762b24);
const CREAM: Ink = C(0xd2c7a0);
const PALE: Ink = C(0xdcd4b6);
const SHADE: Ink = C(0xb3a780);
const STONE: Ink = C(0xc9c2ae);
const GREEN: Ink = C(0x1f5a43);
const GLASS: Ink = C(0x3a4347);
const CURTAIN: Ink = C(0x8d9ba3);
/// The doorway at the street and at its doors, and how deep it is.
pub const STREET: [f32; 2] = [2.3, 5.8];
pub const INNER: [f32; 2] = [3.15, 5.05];
pub const DEEP: f32 = 1.35;
/// Where the brick begins, over the lower cornice.
const LEDGE: f32 = 10.3;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    upper(s, f);
    shop(s, f);
    doorway(s);
    let paints = Paints {
        brick: C(0x7d4334),
        cap: C(0xb5b4ae),
        roof: C(0xd0cec6),
        frame: PALE,
        glass: GLASS,
    };
    let windows: Vec<_> = [1.5, 4.0, 6.5].map(|u| Gap::new(-u, 0.45, [10.8, 12.9], 0.15)).into();
    ROW.draw(s, &SITE, &paints, 15.3, &windows);
    for (u, v) in [(6.2, 9.0), (6.2, 11.0), (6.2, 12.9)] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.45, u + 0.45], [14.4, 15.45], [v - 0.4, v + 0.4]);
    }
    SITE.cuboid(s, C(0xb9b7ae), [3.5, 4.9], [14.5, 14.95], [7.8, 9.8]);
}

fn upper(s: &mut Scene, f: Face) {
    let windows = [1.3, 3.1, 4.9, 6.7].map(|u| Gap::new(u, 0.47, [10.86, 13.62], 0.16));
    brickwork(s, BRICK, f, [0.0, WIDE], [LEDGE, 15.3], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: PALE,
                glass: GLASS,
                panes: [2, 2],
                blind: None,
            },
        );
        for side in [-1.0, 1.0] {
            let c = w.u + side * 0.27;
            slab(s, CURTAIN, f, [c - 0.15, c + 0.15], [10.95, 13.3], [-0.142, -0.13]);
        }
        casing(s, CREAM, f, w, 0.08);
        hood(s, C(0x94402f), f, w, 0.34, 0.0, 0.03);
        // Stones with slanting heads beside the arch.
        for side in [-1.0, 1.0] {
            let (near, far) = (w.u + side * 0.5, w.u + side * 0.88);
            let mut stone = vec![
                [near, 13.22],
                [near, 13.6],
                [w.u + side * 0.66, 13.92],
                [far, 13.62],
                [far, 13.22],
            ];
            if side > 0.0 {
                stone.reverse();
            }
            prism(s, STONE, f, &stone, [0.0, 0.07]);
        }
        slab(s, STONE, f, [w.u - 0.66, w.u + 0.66], [10.68, 10.86], [0.0, 0.12]);
        for i in 0..6 {
            let u = w.u - 0.35 + 0.14 * i as f32;
            slab(s, LINE, f, [u - 0.04, u + 0.04], [10.56, 10.68], [0.0, 0.06]);
        }
        for u in [w.u - 0.55, w.u + 0.55] {
            slab(s, STONE, f, [u - 0.08, u + 0.08], [10.5, 10.68], [0.0, 0.1]);
        }
    }
    // The cornice: a field with brackets, a ledge, and a band of roses with half of the year.
    slab(s, CREAM, f, [0.0, WIDE], [14.72, 14.8], [0.0, 0.1]);
    slab(s, SHADE, f, [0.0, WIDE], [14.8, 15.38], [0.0, 0.05]);
    for i in 0..7 {
        let u = 0.2 + (WIDE - 0.4) * i as f32 / 6.0;
        let half = if i == 0 || i == 6 { 0.18 } else { 0.09 };
        slab(s, PALE, f, [u - half, u + half], [14.725, 15.0], [0.0, 0.16]);
        slab(s, PALE, f, [u - half, u + half], [15.0, 15.38], [0.0, 0.32]);
    }
    for (y, d) in [([15.38, 15.46], 0.36), ([15.46, 15.56], 0.44)] {
        slab(s, CREAM, f, [0.0, WIDE], y, [-0.3, d]);
    }
    slab(s, CREAM, f, [0.0, WIDE], [15.56, 16.1], [-0.3, 0.26]);
    slab(s, PALE, f, [0.0, WIDE], [16.1, 16.2], [-0.32, 0.34]);
    for i in 0..12 {
        let u = 0.95 + 0.57 * i as f32;
        ring(s, PALE, f, [u, 15.84], 0.06, 0.13, [0.26, 0.29]);
        disc(s, PALE, f, [u, 15.84], 0.04, 0.3);
    }
    s.letters(Mat::Butter, "94", f.p(0.36, 15.84, 0.275), f.right, f.out, 0.042);
    for u in [0.12, WIDE - 0.12] {
        let p: Vec3 = f.p(u, 0.0, 0.1);
        lathe(
            s,
            C(0x9a9a92),
            [p.x, p.z],
            &[
                (16.2, 0.1),
                (16.28, 0.05),
                (16.36, 0.12),
                (16.48, 0.14),
                (16.56, 0.05),
                (16.66, 0.06),
                (16.76, 0.0),
            ],
            10,
            0.0,
        );
    }
}

/// The lower cornice, the sign, and the two windows of the shop.
fn shop(s: &mut Scene, f: Face) {
    for u in [[0.0, 0.42], [WIDE - 0.42, WIDE]] {
        slab(s, C(0x9a4a40), f, u, [FOOT, 9.6], [-0.3, 0.0]);
    }
    for (y, d) in [
        ([9.56, 9.66], 0.08),
        ([9.66, 9.95], 0.14),
        ([9.95, 10.08], 0.24),
        ([10.08, 10.2], 0.34),
        ([10.2, LEDGE], 0.42),
    ] {
        slab(s, if d == 0.14 { CREAM } else { PALE }, f, [0.0, WIDE], y, [-0.3, d]);
    }
    let (a, b) = (0.42, WIDE - 0.42);
    slab(s, CREAM, f, [a, b], [9.44, 9.56], [-0.3, 0.02]);
    slab(s, GREEN, f, [a, b], [9.08, 9.44], [-0.3, 0.03]);

    s.letters(
        Mat::Gold,
        "ORCHARD BELL REALTY",
        f.p(WIDE / 2.0, 9.26, 0.036),
        f.right,
        f.out,
        0.03,
    );
    slab(s, CREAM, f, [a, b], [8.95, 9.08], [-0.3, 0.05]);
    for [l, r] in [[a, STREET[0]], [STREET[1], b]] {
        slab(s, CREAM, f, [l, r], [FOOT, 6.5], [-0.3, 0.0]);
        for y in [[6.02, 6.05], [6.36, 6.39]] {
            slab(s, SHADE, f, [l + 0.1, r - 0.1], y, [0.0, 0.015]);
        }
        slab(s, PALE, f, [l, r], [6.5, 6.6], [-0.3, 0.06]);
        slab(s, GLASS, f, [l + 0.14, r - 0.16], [6.6, 8.95], [-0.16, -0.1]);
        for u in [[l, l + 0.14], [r - 0.16, r]] {
            slab(s, CREAM, f, u, [6.6, 8.95], [-0.3, 0.02]);
        }
        slab(s, PALE, f, [l + 0.14, r - 0.16], [8.87, 8.95], [-0.1, 0.0]);
    }
    // Two plaques on the brick.
    slab(s, C(0x2a2826), f, [0.09, 0.35], [7.35, 7.55], [0.0, 0.02]);
    disc(s, C(0x2a2826), f, [0.22, 7.14], 0.13, 0.02);
    s.letters(Mat::Trim, "1894", f.p(0.22, 7.14, 0.026), f.right, f.out, 0.008);
}

/// The deep doorway: a door in the slanting side to the east, glass in the other, and a wide door behind.
fn doorway(s: &mut Scene) {
    let head = 8.95;
    // Its ceiling.
    let corners = [[STREET[0], 0.0], [STREET[1], 0.0], [INNER[1], DEEP], [INNER[0], DEEP]];
    SITE.level(s, PALE, &corners, head - 0.005, false);
    let (f, half) = SITE.between([STREET[0], 0.0], [INNER[0], DEEP]);
    leaf(s, f, [-half, half], true);
    let (f, half) = SITE.between([INNER[1], DEEP], [STREET[1], 0.0]);
    slab(s, CREAM, f, [-half, half], [STOOP - 0.1, 6.55], [-0.1, 0.0]);
    slab(s, GLASS, f, [0.1 - half, half - 0.1], [6.55, head], [-0.1, -0.05]);
    for u in [[-half, -half + 0.1], [half - 0.1, half]] {
        slab(s, CREAM, f, u, [6.55, head], [-0.1, 0.0]);
    }
    let f = SITE.facing(DEEP);
    let [a, b] = INNER;
    slab(s, CREAM, f, [a, b], [STOOP - 0.1, head], [-0.12, -0.06]);
    // Lights over the door with its number, and long panes beside it.
    let mid = (a + b) / 2.0;
    for (u, w) in [(a + 0.22, 0.14), (mid, 0.42), (b - 0.22, 0.14)] {
        slab(s, GLASS, f, [u - w, u + w], [8.45, 8.8], [-0.06, -0.05]);
    }
    s.letters(Mat::Gold, "686", f.p(mid, 8.62, -0.044), f.right, f.out, 0.035);
    for u in [a + 0.22, b - 0.22] {
        slab(s, GLASS, f, [u - 0.13, u + 0.13], [6.5, 8.15], [-0.06, -0.05]);
        slab(s, SHADE, f, [u - 0.13, u + 0.13], [5.95, 6.3], [-0.06, -0.053]);
    }
    let g = f.moved(mid, 0.0, 0.0);
    slab(s, PALE, g, [-0.5, 0.5], [STOOP + 0.01, 8.2], [-0.06, -0.03]);
    door(s, g, 0.42);
}

/// A slanting side with a door in it and a light above.
fn leaf(s: &mut Scene, f: Face, [a, b]: [f32; 2], light: bool) {
    slab(s, CREAM, f, [a, b], [STOOP - 0.1, 8.95], [-0.1, -0.06]);
    if light {
        slab(s, GLASS, f, [a + 0.25, b - 0.25], [8.4, 8.75], [-0.06, -0.05]);
        slab(s, CREAM, f, [-0.04, 0.04], [8.4, 8.75], [-0.05, -0.04]);
    }
    slab(s, PALE, f, [-0.48, 0.48], [STOOP + 0.01, 8.2], [-0.06, -0.03]);
    door(s, f, 0.4);
}

/// The panes, panel, slot and handle of a door whose middle is at nought.
fn door(s: &mut Scene, f: Face, half: f32) {
    for side in [-1.0, 1.0] {
        let c = side * half * 0.48;
        slab(
            s,
            GLASS,
            f,
            [c - half * 0.34, c + half * 0.34],
            [6.6, 8.05],
            [-0.03, -0.022],
        );
        slab(
            s,
            SHADE,
            f,
            [c - half * 0.34, c + half * 0.34],
            [5.95, 6.3],
            [-0.03, -0.024],
        );
    }
    slab(s, C(0x8a6b3a), f, [-0.12, 0.12], [6.42, 6.48], [-0.03, -0.015]);
    slab(
        s,
        C(0x231e1c),
        f,
        [-half + 0.01, -half + 0.05],
        [6.6, 6.95],
        [-0.03, 0.02],
    );
}
