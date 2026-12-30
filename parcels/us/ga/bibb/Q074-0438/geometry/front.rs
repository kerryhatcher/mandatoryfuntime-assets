//! The three fronts, the walls at the car park and at the back, and the roofs.

use super::*;

const CREAM: Ink = C(0xb7ac97);
const PALE: Ink = C(0xc6bca8);
const SHADE: Ink = C(0x9c9280);
const TAN: Ink = C(0xa79d8b);
const GREEN: Ink = C(0x22362f);
const DEEP_GREEN: Ink = C(0x192923);
const YELLOW_BRICK: Ink = C(0xa88a5c);
const GLASS: Ink = C(0x3f4a50);
const STEEL: Ink = C(0xa5a8a8);
const IRON: Ink = C(0x1b1b1d);
const ROOF: Ink = C(0x5c5d5e);
/// Where the cream front ends and the green one begins.
const SPLIT: f32 = 17.6;
/// The recess of the green shop.
const WAY: [f32; 2] = [22.35, 23.9];
const DEEP: f32 = 1.1;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    cream(s, f);
    green(s, f);
    sides(s);
    roofs(s);
}

/// A sheet of glass in a frame.
fn pane(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], frame: Ink) {
    slab(s, GLASS, f, [a, b], [low, high], [-0.16, -0.1]);
    for u in [[a, a + 0.05], [b - 0.05, b]] {
        slab(s, frame, f, u, [low, high], [-0.1, -0.04]);
    }
    for y in [[low, low + 0.06], [high - 0.06, high]] {
        slab(s, frame, f, [a + 0.05, b - 0.05], y, [-0.1, -0.04]);
    }
}

/// A door of glass in a metal frame, with a light over it.
fn glass_door(s: &mut Scene, f: Face, [a, b]: [f32; 2], [foot, head]: [f32; 2], paper: bool) {
    pane(s, f, [a, b], [foot, foot + 2.15], STEEL);
    pane(s, f, [a, b], [foot + 2.15, head], STEEL);
    if paper {
        slab(
            s,
            C(0xb9c0c2),
            f,
            [a + 0.08, b - 0.08],
            [foot + 0.1, foot + 2.05],
            [-0.1, -0.095],
        );
    }
    slab(
        s,
        STEEL,
        f,
        [a + 0.05, b - 0.05],
        [foot + 0.95, foot + 1.0],
        [-0.09, -0.02],
    );
}

fn cream(s: &mut Scene, f: Face) {
    // A low wall on top, with a post at each party wall, over a long ledge.
    slab(s, PALE, f, [0.0, SPLIT], [8.25, 9.12], [-0.3, -0.06]);
    slab(s, SHADE, f, [-0.02, SPLIT], [9.12, 9.2], [-0.34, 0.0]);
    for u in [0.3, 8.25, SPLIT - 0.35] {
        slab(s, PALE, f, [u - 0.28, u + 0.28], [8.25, 9.2], [-0.3, 0.02]);
    }
    for (y, d) in [
        ([7.72, 7.84], 0.08),
        ([7.84, 7.98], 0.2),
        ([7.98, 8.14], 0.32),
        ([8.14, 8.25], 0.4),
    ] {
        slab(s, PALE, f, [0.0, SPLIT + 0.04], y, [-0.3, d]);
    }
    slab(s, CREAM, f, [0.0, SPLIT], [7.05, 7.72], [-0.3, 0.0]);
    slab(s, PALE, f, [0.0, SPLIT], [6.98, 7.05], [-0.3, 0.05]);
    for u in [[0.0, 0.62], [7.85, 8.65], [16.75, SPLIT]] {
        slab(s, CREAM, f, u, [FOOT, 6.98], [-0.3, 0.0]);
        slab(s, PALE, f, [u[0], u[1]], [7.0, 7.3], [0.0, 0.07]);
        for i in 0..30 {
            let y = 2.6 + 0.145 * i as f32;
            slab(s, SHADE, f, u, [y, y + 0.012], [0.0, 0.003]);
        }
    }
    // Boards over the glass, plain ones and slats.
    for u in [[0.62, 4.1], [4.1, 7.85], [8.65, 12.55]] {
        slab(s, TAN, f, u, [5.45, 6.98], [-0.3, -0.05]);
    }
    for u in [9.95, 11.25] {
        slab(s, SHADE, f, [u - 0.008, u + 0.008], [5.45, 6.98], [-0.05, -0.045]);
    }
    for u in [[12.8, 15.3], [15.5, 16.75]] {
        slab(s, TAN, f, u, [5.45, 6.98], [-0.3, -0.09]);
        for i in 0..7 {
            let y = 5.52 + 0.21 * i as f32;
            slab(s, C(0xb1a794), f, u, [y, y + 0.17], [-0.09, -0.05]);
        }
    }
    for u in [[12.55, 12.8], [15.3, 15.5]] {
        slab(s, SHADE, f, u, [FOOT, 6.98], [-0.3, -0.02]);
    }
    // The first shop: a window with curtains, one over a panel, and a pair of doors.
    slab(s, TAN, f, [0.62, 4.0], [FOOT, 3.25], [-0.3, -0.04]);
    pane(s, f, [0.62, 2.9], [3.25, 5.45], STEEL);
    pane(s, f, [2.9, 4.0], [3.25, 5.45], STEEL);
    for (a, b, c) in [(0.72, 1.7, 1.35), (3.0, 3.9, 3.7)] {
        poly(
            s,
            C(0xb4bfc4),
            f,
            &[[a, 5.38], [a, 3.35], [c, 3.35], [b, 4.4], [b, 5.38]],
            -0.097,
        );
    }
    slab(s, SHADE, f, [4.0, 4.15], [FOOT, 5.45], [-0.3, 0.0]);
    slab(s, PALE, f, [4.15, 6.15], [FOOT, 3.55], [-0.3, -0.02]);
    pane(s, f, [4.15, 6.15], [3.55, 5.45], STEEL);
    slab(s, SHADE, f, [6.15, 6.25], [FOOT, 5.45], [-0.3, 0.0]);
    glass_door(s, f, [6.25, 7.05], [2.55, 5.45], true);
    glass_door(s, f, [7.05, 7.85], [2.55, 5.45], true);
    slab(s, SHADE, f, [6.25, 7.85], [FOOT, 2.55], [-0.3, 0.0]);
    // The second: a wide window, a narrower one over boards, and a door.
    slab(s, TAN, f, [8.65, 12.55], [FOOT, 3.7], [-0.3, -0.03]);
    pane(s, f, [8.65, 10.6], [3.7, 5.45], STEEL);
    pane(s, f, [10.6, 12.55], [3.7, 5.45], STEEL);
    slab(s, C(0xaeb1b3), f, [9.05, 9.95], [3.76, 5.2], [-0.1, -0.095]);
    slab(s, TAN, f, [12.8, 15.3], [FOOT, 3.75], [-0.3, -0.05]);
    for i in 0..10 {
        let u = 12.92 + 0.25 * i as f32;
        slab(s, SHADE, f, [u - 0.012, u + 0.012], [2.9, 3.68], [-0.05, -0.04]);
    }
    slab(s, PALE, f, [12.8, 15.3], [3.75, 3.82], [-0.3, 0.02]);
    pane(s, f, [12.8, 15.3], [3.82, 5.45], STEEL);
    pane(s, f, [15.5, 15.85], [2.95, 5.45], STEEL);
    glass_door(s, f, [15.85, 16.75], [2.95, 5.45], false);
    slab(s, SHADE, f, [15.5, 16.75], [FOOT, 2.95], [-0.3, 0.0]);
}

fn green(s: &mut Scene, f: Face) {
    let (a, b) = (SPLIT, WIDE);
    for (y, d) in [([8.72, 8.84], 0.2), ([8.84, 9.06], 0.34), ([9.06, 9.22], 0.44)] {
        slab(s, GREEN, f, [a - 0.03, b + 0.03], y, [-0.3, d]);
    }
    // Sheet metal that has buckled, then long slats.
    let parts = 14;
    for i in 0..parts {
        let place = |i: usize| a + (b - a) * i as f32 / parts as f32;
        let swell = [0.06, 0.12, 0.08, 0.15, 0.1][i % 5];
        slab(
            s,
            if i % 2 == 0 { GREEN } else { C(0x263c34) },
            f,
            [place(i), place(i + 1)],
            [7.95, 8.72],
            [-0.3, swell],
        );
    }
    slab(s, DEEP_GREEN, f, [a + 0.1, b - 0.95], [5.85, 7.95], [-0.3, 0.0]);
    for i in 0..11 {
        let y = 5.88 + 0.188 * i as f32;
        slab(s, GREEN, f, [a + 0.1, b - 0.95], [y, y + 0.15], [0.0, 0.035]);
    }
    slab(s, GREEN, f, [a, a + 0.1], [FOOT, 7.95], [-0.3, 0.05]);
    slab(s, GREEN, f, [b - 0.95, b], [FOOT, 7.95], [-0.3, 0.05]);
    slab(s, C(0x2d443b), f, [a + 0.3, a + 0.95], [5.95, 6.5], [0.035, 0.06]);
    // Under them: a boarded window, the recess, and a dark window over yellow brick.
    let left = [a + 0.1, WAY[0]];
    slab(s, TAN, f, left, [FOOT, 4.3], [-0.3, -0.05]);
    slab(s, PALE, f, left, [4.3, 4.4], [-0.3, 0.0]);
    slab(s, TAN, f, left, [4.4, 5.85], [-0.3, -0.08]);
    slab(s, C(0x9c6b3e), f, [18.15, 21.35], [4.45, 5.65], [-0.08, -0.05]);
    for (u, y, w) in [(18.4, 4.7, 1.6), (19.6, 5.0, 1.5), (18.5, 5.3, 2.2), (20.1, 5.45, 1.0)] {
        slab(s, C(0x7d5230), f, [u, u + w], [y, y + 0.025], [-0.05, -0.047]);
    }
    let right = [WAY[1], b - 0.95];
    slab(s, YELLOW_BRICK, f, right, [FOOT, 4.36], [-0.3, 0.0]);
    for i in 0..9 {
        let y = 3.15 + 0.14 * i as f32;
        slab(s, C(0x8d734b), f, right, [y, y + 0.012], [0.0, 0.003]);
    }
    slab(s, PALE, f, right, [4.36, 4.46], [-0.3, 0.03]);
    slab(s, TAN, f, right, [4.46, 5.85], [-0.3, -0.1]);
    slab(s, C(0x23272a), f, [24.05, right[1] - 0.08], [4.5, 5.72], [-0.1, -0.06]);
    // The recess, with a barred window at its left side and a wooden door at its back.
    for (g, u) in [(SITE.right(WAY[0]), [0.3, DEEP]), (SITE.left(WAY[1]), [-DEEP, -0.3])] {
        slab(s, TAN, g, u, [STOOP - 0.1, 5.85], [-0.1, 0.0]);
        slab(s, YELLOW_BRICK, g, u, [STOOP - 0.1, 4.3], [0.0, 0.02]);
    }
    SITE.level(
        s,
        C(0x8d8b85),
        &[
            [WAY[0], -0.02],
            [WAY[1], -0.02],
            [WAY[1], DEEP + 0.14],
            [WAY[0], DEEP + 0.14],
        ],
        STOOP,
        true,
    );
    let g = SITE.facing(DEEP);
    slab(s, TAN, g, WAY, [STOOP - 0.1, 5.85], [-0.12, -0.06]);
    slab(s, C(0x4a2d22), g, [22.95, 23.85], [STOOP + 0.01, 5.6], [-0.06, -0.02]);
    slab(s, C(0xcfcdc4), g, [23.32, 23.5], [4.75, 4.95], [-0.02, -0.015]);
    slab(s, C(0xa7a294), g, [23.05, 23.09], [4.1, 4.3], [-0.02, 0.05]);
    slab(s, PALE, f, WAY, [5.8, 5.85], [-DEEP, -0.01]);
    let g = SITE.right(WAY[0]);
    slab(s, C(0xc9c6bc), g, [0.12, 0.98], [4.42, 5.6], [0.0, 0.03]);
    slab(s, GLASS, g, [0.2, 0.9], [4.5, 5.52], [0.03, 0.035]);
    for i in 0..5 {
        let u = 0.27 + 0.14 * i as f32;
        slab(s, C(0xc9c6bc), g, [u - 0.012, u + 0.012], [4.5, 5.52], [0.035, 0.05]);
    }
}

fn sides(s: &mut Scene) {
    let paints = Paints {
        brick: C(0xa9a193),
        cap: C(0x8d8b85),
        roof: ROOF,
        frame: C(0x8f8c82),
        glass: GLASS,
    };
    let windows: Vec<_> = [2.4, 6.4, 11.2, 15.0, 20.0, 24.6]
        .map(|u| Gap::new(-u, 0.45, [5.2, 6.8], 0.12))
        .into();
    ROW.sides(s, &SITE, &paints, 9.1, &windows);
    let b = SITE.behind(REAR);
    for u in [4.3, 13.0, 22.2] {
        slab(s, C(0x5b5148), b, [-u - 0.6, -u + 0.6], [2.2, 4.7], [0.0, 0.05]);
    }
    // The wall at the car park, dark with age towards the back.
    let f = SITE.right(WIDE);
    slab(s, C(0x7b7870), f, [12.4, REAR - 0.02], [FOOT, 8.4], [0.0, 0.012]);
    for (v, sill) in [(8.6, 6.1), (12.9, 6.0), (17.0, 5.9), (21.0, 5.8), (24.8, 5.7)] {
        let w = Gap::new(v, 0.32, [sill, sill + 1.45], 0.2);
        poly(
            s,
            C(0x25282a),
            f,
            &w.head(0.0)
                .into_iter()
                .chain([[v + 0.32, sill], [v - 0.32, sill]])
                .collect::<Vec<_>>(),
            0.02,
        );
        slab(
            s,
            C(0x6b6862),
            f,
            [v - 0.42, v + 0.42],
            [sill - 0.12, sill],
            [0.0, 0.08],
        );
        slab(
            s,
            C(0x8c897f),
            f,
            [v - 0.02, v + 0.02],
            [sill, sill + 1.4],
            [0.02, 0.03],
        );
    }
    slab(s, C(0x6e4a33), f, [17.7, 18.75], [2.9, 5.2], [0.012, 0.05]);
    slab(s, C(0x59402f), f, [17.8, 18.2], [3.1, 5.05], [0.05, 0.06]);
    slab(s, C(0x59402f), f, [18.27, 18.65], [3.1, 5.05], [0.05, 0.06]);
    let hood = |d: f32| {
        [
            f.p(17.55, if d > 0.1 { 5.35 } else { 5.75 }, d),
            f.p(18.9, if d > 0.1 { 5.35 } else { 5.75 }, d),
        ]
    };
    let ([a, b], [c, d]) = (hood(0.02), hood(0.55));
    sheet3(s, C(0x5d3f31), &[a, b, d, c], a + (f.out + Vec3::Y) * 900.0);
    sheet3(
        s,
        C(0x3d2c24),
        &[a, b, d, c].map(|p| p - Vec3::Y * 0.03),
        a - (f.out + Vec3::Y) * 900.0,
    );
    // A box for wires near the street.
    slab(s, C(0x8f9391), f, [0.7, 1.05], [8.05, 8.6], [0.0, 0.15]);
    slab(s, IRON, f, [0.85, 0.88], [8.6, 9.05], [0.0, 0.03]);
}

fn roofs(s: &mut Scene) {
    let (near, far) = (0.31, REAR - 0.28);
    for ([a, b], [y0, y1], ink) in [
        ([0.32, 8.45], [8.05, 7.8], C(0x77797a)),
        ([8.75, 17.45], [8.3, 8.05], C(0x6a6c6e)),
        ([17.75, WIDE - 0.31], [8.75, 8.4], ROOF),
    ] {
        SITE.slope(s, [ink; 2], &[[a, y0, near], [b, y0, near], [b, y1, far], [a, y1, far]]);
    }
    for u in [8.6, 17.6] {
        SITE.cuboid(s, C(0x8b6a5a), [u - 0.16, u + 0.16], [7.6, 9.0], [0.32, far]);
        SITE.cuboid(s, C(0xb5b4ae), [u - 0.2, u + 0.2], [9.0, 9.08], [0.33, far]);
    }
    for ([u, v], [w, d], tall, y) in [
        ([5.3, 14.2], [0.3, 0.3], 0.7, 7.9),
        ([5.0, 17.6], [0.3, 0.3], 0.7, 7.9),
        ([4.4, 21.0], [0.7, 0.4], 0.3, 7.85),
        ([5.1, 25.0], [0.6, 0.6], 0.3, 7.8),
        ([10.0, 18.8], [0.3, 0.3], 0.8, 8.1),
        ([15.3, 21.3], [0.35, 0.35], 0.8, 8.1),
        ([22.2, 16.4], [0.4, 0.4], 0.8, 8.5),
        ([22.2, 13.6], [1.2, 1.4], 0.2, 8.6),
    ] {
        SITE.cuboid(s, C(0x8f9391), [u - w, u + w], [y - 0.1, y + tall], [v - d, v + d]);
    }
    SITE.cuboid(s, C(0xc9ccc4), [12.4, 13.8], [8.1, 8.75], [13.4, 17.2]);
    // Two short chimneys in the wall at the car park.
    for v in [7.0, 14.9] {
        SITE.cuboid(
            s,
            C(0x8f8a80),
            [WIDE - 0.42, WIDE - 0.02],
            [8.6, 9.6],
            [v - 0.3, v + 0.3],
        );
    }
}
