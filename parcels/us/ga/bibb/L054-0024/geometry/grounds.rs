//! The ground, the drive and the walks, the gates and the fence on Tucker Road, the garage, and the trees. Places are
//! `[u, v]` unless they are on the map.

use super::*;
use garden::YARD;

/// The surveyed ground every five metres from here. The lawn behind is held up by walls, so the ground at its far end is
/// that of the walk below.
const CORNER: Vec2 = Vec2::new(-8660.0, 1200.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 17]; 21] = [
    [44.17, 44.15, 44.23, 44.23, 44.12, 44.03, 44.06, 44.03, 44.02, 43.46, 43.47, 43.22, 43.01, 42.93, 43.00, 42.46, 42.32],
    [44.07, 44.12, 44.13, 44.09, 43.98, 43.97, 43.82, 43.79, 43.95, 43.36, 43.32, 43.08, 42.85, 42.70, 42.96, 42.15, 42.09],
    [43.94, 44.01, 43.96, 43.94, 43.96, 43.91, 43.72, 43.73, 43.68, 43.20, 43.19, 42.91, 42.71, 42.62, 42.53, 41.98, 41.90],
    [44.05, 44.02, 44.03, 44.00, 43.92, 43.83, 43.65, 43.59, 43.46, 43.09, 43.03, 42.79, 42.61, 42.46, 42.33, 41.91, 41.82],
    [43.92, 43.86, 44.01, 43.77, 43.94, 43.83, 43.86, 43.41, 43.25, 43.16, 42.91, 42.69, 42.51, 42.36, 42.17, 41.97, 41.73],
    [43.85, 43.86, 43.84, 43.78, 43.77, 43.74, 43.82, 43.33, 43.18, 43.15, 43.00, 42.71, 42.43, 42.32, 42.15, 41.91, 41.72],
    [43.82, 43.75, 43.77, 43.75, 44.01, 43.80, 43.83, 43.21, 43.12, 43.20, 42.99, 42.72, 42.54, 42.27, 42.06, 41.82, 41.63],
    [43.81, 43.80, 43.79, 43.81, 44.08, 43.79, 43.83, 43.18, 43.10, 43.11, 42.99, 42.75, 42.59, 42.32, 42.07, 41.82, 41.56],
    [43.76, 43.92, 43.82, 43.83, 44.11, 43.81, 43.82, 43.14, 43.09, 42.90, 42.76, 42.58, 42.41, 42.18, 41.94, 41.77, 41.57],
    [43.68, 43.81, 43.83, 43.81, 43.89, 43.79, 43.81, 43.19, 43.04, 42.85, 42.74, 42.52, 42.32, 42.09, 41.89, 41.68, 41.51],
    [43.67, 43.77, 43.96, 43.84, 43.81, 43.80, 43.80, 43.82, 43.37, 42.95, 42.75, 42.46, 42.18, 41.91, 41.75, 41.41, 40.88],
    [43.67, 43.77, 43.84, 44.01, 43.87, 43.91, 43.84, 43.86, 43.76, 42.60, 42.08, 41.82, 41.55, 41.33, 41.15, 41.26, 40.63],
    [43.63, 43.73, 43.74, 43.96, 43.96, 43.90, 43.78, 43.76, 43.79, 42.60, 42.07, 41.74, 41.45, 41.23, 41.09, 40.96, 40.58],
    [43.60, 43.63, 43.75, 43.84, 43.95, 43.90, 43.77, 43.80, 43.77, 42.60, 42.04, 41.79, 41.40, 41.22, 41.07, 40.96, 40.44],
    [43.54, 43.71, 43.76, 43.81, 43.80, 43.47, 43.59, 43.63, 43.35, 42.60, 42.00, 41.69, 41.37, 41.07, 40.88, 40.58, 40.22],
    [43.52, 43.59, 43.75, 43.75, 43.59, 43.45, 43.34, 43.37, 42.72, 42.17, 41.76, 41.48, 40.79, 40.40, 40.29, 40.26, 39.90],
    [43.43, 43.32, 43.61, 43.69, 43.56, 43.44, 43.13, 43.24, 41.58, 41.71, 41.32, 41.09, 40.94, 40.20, 40.12, 40.04, 39.56],
    [43.38, 42.68, 43.51, 43.45, 43.51, 43.22, 42.76, 42.77, 41.83, 41.51, 41.24, 40.88, 40.61, 40.10, 39.98, 39.93, 39.33],
    [42.19, 42.22, 42.28, 42.37, 43.39, 42.49, 42.54, 42.65, 41.55, 41.34, 41.21, 40.77, 40.39, 40.10, 39.96, 39.77, 39.33],
    [42.20, 42.23, 42.26, 42.31, 42.33, 42.26, 42.46, 41.69, 41.41, 41.26, 40.79, 40.51, 40.11, 39.63, 39.33, 39.15, 38.67],
    [42.30, 42.34, 42.36, 42.36, 42.48, 42.35, 42.17, 41.79, 41.52, 40.96, 40.43, 40.20, 40.04, 39.44, 38.98, 38.93, 38.90],
];

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    // The lane behind keeps the height of its bed.
    if p.y < 1249.0 && p.x > -8630.0 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

/// The piers of the gates.
const PIERS: [[f32; 2]; 4] = [[-28.3, -17.8], [-22.7, -17.5], [21.8, -22.1], [26.8, -22.3]];
/// The iron fence on its low wall, along the road.
const FENCE: [[f32; 2]; 2] = [[-22.2, -18.6], [21.2, -23.3]];
/// The low walls that hold the lawns beside the drive to the south.
const HOLD: [&[[f32; 2]]; 3] = [
    &[
        [13.3, -15.4],
        [16.2, -15.4],
        [18.4, -16.2],
        [20.4, -17.7],
        [21.8, -19.6],
        [22.1, -21.6],
    ],
    &[
        [13.3, -11.8],
        [17.5, -12.1],
        [19.8, -11.8],
        [21.6, -10.8],
        [23.0, -9.0],
        [23.6, -6.4],
        [23.7, -2.8],
    ],
    &[[27.3, -22.4], [30.6, -22.8], [34.0, -23.2]],
];
/// The garage.
const GARAGE: [f32; 4] = [-17.5, 20.3, -9.2, 26.4];
const UNIT: [f32; 4] = [11.3, 4.2, 12.1, 5.0];

fn drive() -> Vec<[f32; 2]> {
    vec![
        [-31.0, -27.0],
        [-22.9, -26.5],
        [-23.2, -18.0],
        [-22.0, -15.8],
        [-19.0, -15.1],
        [13.3, -15.3],
        [18.3, -16.0],
        [21.7, -19.5],
        [21.9, -27.0],
        [26.9, -27.4],
        [26.6, -21.0],
        [30.5, -14.0],
        [31.0, 0.0],
        [24.0, 0.0],
        [23.3, -9.0],
        [19.6, -11.9],
        [-18.0, -11.8],
        [-24.0, -12.8],
        [-27.6, -17.0],
    ]
}

/// The fan of the drive before the house, and the walk to its stair round a small lawn.
fn fan() -> Vec<[f32; 2]> {
    let mut all = vec![
        [-7.9, -15.2],
        [-6.9, -16.4],
        [-4.9, -16.6],
        [-4.6, -17.7],
        [-1.8, -17.8],
    ];
    all.extend((0..=8).map(|i| {
        let t = PI + PI * i as f32 / 8.0;
        [-0.5 + 1.25 * t.cos(), -17.8 + 1.25 * t.sin()]
    }));
    all.extend([[0.8, -17.8], [3.6, -17.7], [4.2, -16.6], [6.2, -16.4], [7.0, -15.2]]);
    all
}

fn ellipse(rx: f32, ry: f32, v: f32) -> Vec<[f32; 2]> {
    (0..32)
        .map(|i| {
            let t = TAU * i as f32 / 32.0;
            [-0.3 * (rx / 6.0) + rx * t.cos(), v + ry * t.sin()]
        })
        .collect()
}

/// The walk behind the garden, which curves to the north.
fn walk() -> Vec<[f32; 2]> {
    vec![
        [-15.0, 2.0],
        [-12.2, 1.6],
        [-11.7, 14.6],
        [-8.0, 15.0],
        [-8.0, 17.4],
        [-44.0, 17.0],
        [-49.0, 16.6],
        [-51.5, 13.4],
        [-53.0, 9.0],
        [-52.8, 5.0],
        [-50.3, 5.0],
        [-50.0, 9.0],
        [-48.6, 12.6],
        [-46.0, 14.4],
        [-40.0, 14.6],
        [-40.0, 12.7],
        [-15.0, 12.7],
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let mut on = |mat: Mat, line: &[[f32; 2]], rank: i32| s.lay(tile, mat, &SITE.outline(line), rank as _);
    let rect = |[u0, v0, u1, v1]: [f32; 4]| [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    on(
        Mat::Lawn,
        &[
            [-28.0, -17.0],
            [-22.0, -19.0],
            [21.5, -23.6],
            [24.0, -9.0],
            [24.0, 17.0],
            [-60.0, 19.6],
            [-60.0, 13.0],
            [-43.0, -14.0],
            [-39.0, -17.0],
        ],
        1,
    );
    // Leaves under the trees in the north and the south, and along the lower walk.
    on(
        Mat::Mulch,
        &[[-46.0, -8.0], [-40.0, -4.0], [-40.0, 12.4], [-47.0, 12.4], [-49.0, 5.0]],
        2,
    );
    on(
        Mat::Mulch,
        &[
            [31.0, -21.0],
            [38.0, -23.0],
            [38.0, 30.0],
            [14.0, 30.0],
            [17.0, 18.0],
            [31.0, 0.0],
        ],
        2,
    );
    on(Mat::Mulch, &rect([-8.1, 31.0, 8.1, 61.5]), 2);
    on(Mat::Paver, &walk(), 3);
    on(Mat::Concrete, &drive(), 3);
    on(Mat::Concrete, &fan(), 3);
    on(Mat::Paver, &rect([-39.6, -2.4, -15.0, 9.4]), 4);
    on(Mat::Concrete, &ellipse(6.0, 3.2, -4.3), 4);
    on(Mat::Concrete, &rect([-1.4, -12.0, 1.0, -7.0]), 4);
    on(Mat::Lawn, &ellipse(3.6, 1.15, -4.45), 5);
    on(Mat::Concrete, &rect([-18.6, 17.4, -8.6, 20.3]), 3);
}

/// Shrubs: places, their size, and their leaves.
const SHRUBS: [([f32; 2], f32, Mat); 20] = [
    ([12.0, -0.8], 0.8, Mat::DarkLeaf),
    ([20.4, 9.4], 0.9, Mat::FreshLeaf),
    ([5.6, 18.0], 0.75, Mat::DarkLeaf),
    ([-6.4, 21.0], 0.7, Mat::DarkLeaf),
    ([-2.7, 16.62], 0.4, Mat::FreshLeaf),
    ([2.7, 16.62], 0.4, Mat::FreshLeaf),
    ([27.4, 2.0], 1.2, Mat::DarkLeaf),
    ([29.0, 4.4], 1.3, Mat::DarkLeaf),
    ([25.4, 3.6], 1.0, Mat::FreshLeaf),
    ([33.0, 4.0], 1.3, Mat::DarkLeaf),
    ([24.0, 14.0], 1.2, Mat::DarkLeaf),
    ([20.0, 16.6], 1.0, Mat::FreshLeaf),
    ([15.8, 16.4], 0.9, Mat::DarkLeaf),
    ([11.0, 19.0], 0.9, Mat::FreshLeaf),
    ([12.6, 24.0], 1.0, Mat::DarkLeaf),
    ([-42.6, -9.4], 1.4, Mat::DarkLeaf),
    ([-44.0, -7.0], 1.5, Mat::DarkLeaf),
    ([-41.2, -7.2], 1.4, Mat::DarkLeaf),
    ([-45.0, 11.0], 1.4, Mat::DarkLeaf),
    ([-42.4, 11.6], 1.3, Mat::DarkLeaf),
];

pub fn build(m: &mut Model) {
    let [u0, v0, u1, v1] = GARAGE;
    m.floor(
        area([u0 + 0.04, v0 - 0.1, u1 - 0.04, v1 - 0.04]),
        YARD - 0.05,
        0.9,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        area([u0 - 0.1, v0 - 0.1, u1 + 0.1, v1 + 0.1]),
        YARD + 3.0,
        0.16,
        Mat::Charcoal,
        Mat::Pine,
    );
    // Square to its own stretch of the wall, which turns a little from the front of the house.
    let street = SITE.turned(Vec2::new(-0.2, -5.2).normalize());
    let p = SITE.at(-37.2, -17.6);
    m.sign(
        "VILLA ALBICINI",
        Mat::Charcoal,
        p + Vec2::new(street.x, street.z) * 0.205,
        map::ground(p) + 1.75,
        Vec2::new(street.x, street.z),
        0.022,
    );
}

/// A pier of the gates: bands of orange and cream, a cornice, and an urn.
fn pier(s: &mut Scene, [u, v]: [f32; 2]) {
    let low = map::ground(SITE.at(u, v)) - 0.4;
    let mut y = low;
    let mut step = |s: &mut Scene, ink: Ink, half: f32, tall: f32| {
        SITE.cuboid(s, ink, [u - half, u + half], [y, y + tall], [v - half, v + half]);
        y += tall;
    };
    step(s, C(0xc96f4b), 0.43, 0.75);
    for _ in 0..5 {
        step(s, CREAM, 0.48, 0.16);
        step(s, C(0xc96f4b), 0.43, 0.42);
    }
    step(s, CREAM, 0.48, 0.14);
    step(s, CREAM, 0.42, 0.42);
    step(s, CREAM, 0.5, 0.1);
    step(s, SHADOW, 0.6, 0.1);
    step(s, CREAM, 0.52, 0.06);
    let p = SITE.at(u, v).to_array();
    lathe(
        s,
        C(0xc2b592),
        p,
        &[
            (y, 0.2),
            (y + 0.08, 0.2),
            (y + 0.12, 0.09),
            (y + 0.22, 0.08),
            (y + 0.34, 0.2),
            (y + 0.55, 0.25),
            (y + 0.62, 0.19),
            (y + 0.7, 0.24),
            (y + 0.76, 0.15),
            (y + 0.86, 0.06),
            (y + 0.96, 0.02),
        ],
        14,
        0.0,
    );
}

pub fn draw(s: &mut Scene) {
    for p in PIERS {
        pier(s, p);
    }
    fence(s);
    for line in HOLD {
        for w in line.windows(2) {
            low_wall(s, w[0], w[1]);
        }
    }
    for ([u, v], size, leaf) in SHRUBS {
        outdoors::shrub(s, SITE.at(u, v), size, leaf);
    }
    garage(s);
    fan_lines(s);
    // The unit that cools the house.
    let y = map::ground(SITE.at(11.7, 4.6));
    let [u0, v0, u1, v1] = UNIT;
    SITE.cuboid(s, C(0x8d8f8c), [u0, u1], [y - 0.1, y + 0.9], [v0, v1]);
    drum(
        s,
        C(0x34373a),
        SITE.at(11.7, 4.6).to_array(),
        (y + 0.9, 0.33),
        (y + 0.92, 0.33),
        18,
        0.0,
    );
    for i in 0..8 {
        let h = y + 0.1 + 0.095 * i as f32;
        slab(
            s,
            C(0x5d605e),
            SITE.left(u0),
            [-v1 + 0.05, -v0 - 0.05],
            [h, h + 0.04],
            [0.0, 0.004],
        );
    }
}

/// Spikes of iron that curve toward the road, on a low wall with ivy, and the hedge behind them.
fn fence(s: &mut Scene) {
    let (a, b) = (Vec2::from(FENCE[0]), Vec2::from(FENCE[1]));
    let long = a.distance(b);
    let out = (b - a).normalize().perp();
    let out = if out.y > 0.0 { -out } else { out };
    let count = (long / 0.17) as usize;
    let place = |t: f32, by: f32, up: f32| {
        let p = a.lerp(b, t) + out * by;
        let at = SITE.at(p.x, p.y);
        let g = SITE.at(a.lerp(b, t).x, a.lerp(b, t).y);
        Vec3::new(at.x, map::ground(g) + up, at.y)
    };
    let pieces = 16;
    for i in 0..pieces {
        let (t, u) = (i as f32 / pieces as f32, (i + 1) as f32 / pieces as f32);
        beam(s, C(0x9b8f7d), place(t, 0.0, 0.0), place(u, 0.0, 0.0), [0.36, 0.9]);
        for up in [0.6, 1.0] {
            beam(s, BLACK, place(t, 0.0, up), place(u, 0.0, up), [0.03, 0.05]);
        }
    }
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        for w in [[0.0, 0.42], [0.09, 0.75], [0.05, 1.05], [0.2, 1.35]].windows(2) {
            beam(
                s,
                BLACK,
                place(t, w[0][0], w[0][1]),
                place(t, w[1][0], w[1][1]),
                [0.035, 0.035],
            );
        }
    }
    let mut dice = Dice(23);
    for i in 0..(long / 0.5) as usize {
        let t = (i as f32 + 0.5) * 0.5 / long;
        for (by, up, size) in [(0.22, 0.2, 0.26), (-0.75, 0.5, 0.6), (-0.8, 1.25, 0.55)] {
            let p = place(t, by + 0.1 * dice.roll(), up + 0.2 * dice.roll());
            s.mat(if dice.roll() < 0.3 { Mat::FreshLeaf } else { Mat::Ivy })
                .tuft(p, Vec3::splat(size));
        }
    }
}

/// A low wall with a coping, whose foot follows the ground.
fn low_wall(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let (p, q) = (SITE.at(a[0], a[1]), SITE.at(b[0], b[1]));
    let at = |p: Vec2, up: f32| Vec3::new(p.x, map::ground(p) + up, p.y);
    beam(s, C(0xc88a6c), at(p, 0.05), at(q, 0.05), [0.24, 0.9]);
    beam(s, CREAM, at(p, 0.56), at(q, 0.56), [0.34, 0.13]);
    drum(
        s,
        CREAM,
        p.to_array(),
        (at(p, 0.5).y, 0.17),
        (at(p, 0.63).y, 0.17),
        10,
        0.0,
    );
}

/// The garage with its wide opening to the court, and over it two scrolls with balls.
fn garage(s: &mut Scene) {
    let [u0, v0, u1, v1] = GARAGE;
    let (low, high) = (42.4, YARD + 3.2);
    for (u, v) in [
        ([u0, u0 + 0.3], [v0 + 0.3, v1]),
        ([u1 - 0.3, u1], [v0 + 0.3, v1]),
        ([u0 + 0.3, u1 - 0.3], [v1 - 0.3, v1]),
    ] {
        SITE.cuboid(s, RUST_BACK, u, [low, high], v);
    }
    for u in [[u0, u0 + 1.4], [u1 - 1.4, u1]] {
        SITE.cuboid(s, RUST_BACK, u, [low, high], [v0, v0 + 0.3]);
    }
    SITE.cuboid(s, RUST_BACK, [u0 + 1.4, u1 - 1.4], [YARD + 2.4, high], [v0, v0 + 0.3]);
    let around = [
        ([u0 - 0.06, u1 + 0.06], [v1 - 0.32, v1 + 0.06]),
        ([u0 - 0.06, u0 + 0.36], [v0 + 0.36, v1 - 0.32]),
        ([u1 - 0.36, u1 + 0.06], [v0 + 0.36, v1 - 0.32]),
    ];
    for (u, v) in around {
        SITE.cuboid(s, CREAM, u, [high, high + 0.14], v);
    }
    // The front's top sweeps up twice.
    let f = SITE.facing(v0);
    let middle = (u0 + u1) / 2.0;
    let mut line = vec![[u0, high + 0.05]];
    let peak = 1.05;
    let half = (u1 - u0) / 2.0;
    for i in 0..=24 {
        let x = -1.0 + 2.0 * i as f32 / 24.0;
        let d = (x.abs() - 0.38).abs() / if x.abs() > 0.38 { 0.62 } else { 0.38 };
        line.push([middle + x * half * 0.98, high + 0.06 + peak * (1.0 - d).powi(2)]);
    }
    line.push([u1, high + 0.05]);
    let shape: Vec<_> = [[u1, high - 0.02], [u0, high - 0.02]]
        .into_iter()
        .chain(line.iter().copied())
        .collect();
    prism(s, RUST_BACK, f, &shape, [-0.3, 0.0]);
    poly(
        s,
        RUST_BACK,
        SITE.behind(v0 + 0.3),
        &shape.iter().map(|[u, y]| [-u, *y]).collect::<Vec<_>>(),
        0.0,
    );
    for w in line.windows(2) {
        beam(
            s,
            CREAM,
            SITE.p3(w[0][0], w[0][1] + 0.05, v0 + 0.15),
            SITE.p3(w[1][0], w[1][1] + 0.05, v0 + 0.15),
            [0.42, 0.12],
        );
    }
    for way in [-0.372, 0.372] {
        ball(
            s,
            C(0xa79c86),
            SITE.at(middle + way * half, v0 + 0.15),
            high + 1.16,
            0.19,
        );
    }
    for way in [-1.0, 1.0] {
        let (a, b) = (middle + way * 0.55, middle + way * 2.7);
        slab(
            s,
            C(0xcdb8a4),
            f,
            [a.min(b), a.max(b)],
            [YARD + 2.55, YARD + 3.1],
            [0.0, 0.02],
        );
    }
    ring(s, RUST_BACK, f, [middle, YARD + 2.83], 0.3, 0.42, [0.0, 0.03]);
    disc(s, C(0xcdb8a4), f, [middle, YARD + 2.83], 0.3, 0.025);
}

const RUST_BACK: Ink = C(0xa9654d);

/// The dark joints between the parts of the fan before the house.
fn fan_lines(s: &mut Scene) {
    for i in 0..9 {
        let t = PI * (1.07 + 0.86 * i as f32 / 8.0);
        let far = if (t - 1.5 * PI).abs() < 0.7 { 5.2 } else { 6.6 };
        let line = |r: f32| Vec2::new(-0.5 + r * t.cos(), -12.8 + r * t.sin() * 0.72);
        for k in 0..4 {
            let (a, b) = (
                line(0.9 + (far - 0.9) * k as f32 / 4.0),
                line(0.9 + (far - 0.9) * (k + 1) as f32 / 4.0),
            );
            let at = |p: Vec2| {
                let q = SITE.at(p.x, p.y);
                Vec3::new(q.x, map::ground(q) + 0.012, q.y)
            };
            let side = SITE.turned((b - a).normalize().perp()) * 0.025;
            let (a, b) = (at(a), at(b));
            sheet3(
                s,
                C(0x6b6256),
                &[a - side, b - side, b + side, a + side],
                a + Vec3::Y * 500.0,
            );
        }
    }
}
