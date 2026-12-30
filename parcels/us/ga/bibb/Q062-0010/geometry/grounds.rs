//! The grounds: the drive to the garage with its low wall, the brick stoop and the slate walk, the terrace behind the house
//! with the ladder to the deck, and the few shrubs under the pines. Places are `[u, v]` of `SITE` unless they are on the map.

use super::*;
use outdoors::{shrub, steps};

/// The corners of the lot, on the map.
pub const LOT: [[f32; 2]; 5] = [
    [-2427.6, -2857.3],
    [-2430.0, -2859.4],
    [-2479.7, -2799.6],
    [-2455.9, -2780.8],
    [-2410.6, -2839.8],
];

/// The surveyed ground every five metres from here. By the garage the lawn is up to half a metre lower than it is, as the
/// grid is too wide for the low wall that holds it up.
const CORNER: Vec2 = Vec2::new(-2480.0, -2860.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 16]; 17] = [
    [27.33, 27.54, 27.79, 27.79, 27.77, 27.93, 27.99, 28.08, 28.28, 28.44, 28.72, 28.57, 28.86, 28.76, 28.30, 27.97],
    [27.34, 27.63, 27.85, 27.96, 28.05, 28.18, 28.37, 28.54, 28.54, 28.86, 28.97, 29.10, 29.13, 29.29, 28.85, 28.51],
    [27.40, 27.82, 28.05, 28.48, 28.33, 28.48, 28.76, 28.76, 29.02, 29.02, 29.29, 29.58, 29.50, 29.47, 29.66, 29.18],
    [27.80, 27.79, 28.45, 28.66, 28.87, 28.86, 28.93, 29.08, 29.26, 29.48, 29.62, 29.71, 29.79, 29.78, 29.85, 30.01],
    [27.60, 27.73, 28.51, 29.07, 28.84, 29.04, 29.07, 29.35, 29.48, 29.93, 29.89, 30.01, 30.14, 30.33, 30.25, 30.25],
    [27.47, 27.64, 28.52, 29.13, 29.08, 29.05, 29.22, 29.49, 29.70, 30.35, 30.33, 30.31, 30.54, 30.76, 30.82, 30.55],
    [27.50, 27.96, 28.44, 28.55, 28.57, 29.19, 29.41, 29.39, 29.55, 30.53, 30.69, 30.68, 30.98, 31.36, 31.41, 31.31],
    [27.21, 27.49, 27.96, 28.48, 28.52, 29.01, 29.17, 29.46, 30.70, 30.88, 30.91, 31.06, 31.49, 31.74, 31.82, 31.67],
    [27.31, 27.68, 27.96, 28.37, 28.71, 29.08, 29.26, 29.70, 30.90, 30.90, 31.02, 31.43, 31.81, 32.13, 31.92, 31.81],
    [27.46, 27.68, 28.18, 28.30, 28.87, 29.15, 29.50, 30.35, 30.85, 30.80, 30.90, 31.50, 31.71, 31.82, 31.87, 31.68],
    [27.48, 27.81, 27.89, 28.68, 28.74, 29.05, 29.43, 29.97, 30.55, 30.62, 30.77, 31.23, 31.61, 31.48, 31.39, 31.25],
    [27.57, 27.82, 27.90, 28.55, 28.76, 29.10, 29.40, 29.78, 30.03, 30.42, 30.45, 30.71, 31.46, 31.42, 30.90, 30.61],
    [27.72, 27.79, 28.17, 28.60, 28.77, 29.02, 29.48, 29.75, 30.20, 30.36, 30.35, 30.51, 30.69, 30.65, 30.61, 29.88],
    [27.33, 27.80, 27.95, 28.49, 28.85, 29.14, 29.41, 29.69, 30.25, 30.16, 30.25, 30.15, 29.33, 29.38, 29.95, 29.21],
    [27.27, 27.54, 27.84, 28.25, 28.64, 28.94, 29.56, 29.85, 29.94, 29.91, 29.71, 29.57, 29.10, 29.05, 28.46, 28.50],
    [26.71, 27.13, 27.51, 27.66, 28.31, 28.89, 29.31, 29.74, 29.86, 29.64, 29.16, 28.77, 28.83, 28.12, 28.20, 27.97],
    [26.25, 26.51, 27.02, 27.59, 28.01, 28.30, 29.05, 29.13, 29.21, 28.91, 28.39, 28.00, 27.51, 27.18, 27.03, 27.25],
];

/// The height of a point of the ground grid, which is `natural` away from here. The road keeps its own.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let [corner, end] = [LOT[1], LOT[4]].map(Vec2::from);
    if (end - corner).perp_dot(p - corner) < 0.0 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

/// The drive, from the road past the neighbour's to the garage, on the map.
fn drive() -> Vec<[f32; 2]> {
    let mut all = vec![
        [-2433.4, -2866.4],
        [-2430.2, -2864.4],
        [-2435.2, -2856.6],
        [-2440.6, -2849.4],
        [-2442.6, -2845.0],
    ];
    all.extend(
        [
            [17.4, -10.2],
            [13.6, -7.4],
            [11.1, -4.75],
            [9.45, -4.2],
            [9.32, 0.05],
            [9.6, 1.2],
            [13.4, 1.4],
        ]
        .map(|[u, v]| SITE.at(u, v).to_array()),
    );
    all.extend([[-2448.6, -2840.4], [-2445.8, -2848.6], [-2439.6, -2857.6]]);
    all
}

/// The low wall between the drive and the lawn.
const EDGE: [[f32; 2]; 4] = [[9.75, -4.45], [11.2, -5.0], [13.8, -7.7], [16.9, -10.5]];
/// The terrace, and the middles of the head and the foot of its steps.
const SLATES: [f32; 4] = [-8.35, 4.71, -0.96, 7.6];
const DOWN: [[f32; 2]; 2] = [[-2.35, 7.6], [-2.35, 8.5]];
/// The brick stoop, its lower step, and the slate in front of it.
const STOOP: [f32; 4] = [0.3, -1.45, 2.64, 0.33];
const TREAD: [f32; 4] = [-0.25, -1.85, 2.3, -1.45];
const WALK: [f32; 4] = [0.2, -6.4, 1.75, -1.85];
/// The step at the side door by the garage.
const SIDE_STEP: [f32; 4] = [6.77, 2.6, 7.9, 3.8];

pub fn paint(s: &mut Scene, tile: IVec2) {
    let on_map = |places: &[[f32; 2]]| wound(places.iter().map(|&[u, v]| SITE.at(u, v).to_array()).collect());
    // Needles and leaves lie under the trees, with thin grass in the light in front.
    s.lay(tile, Mat::Mulch, &wound(LOT.to_vec()), 1);
    s.lay(
        tile,
        Mat::Lawn,
        &wound(vec![
            [-2428.6, -2855.6],
            [-2437.6, -2845.0],
            [-2439.2, -2838.6],
            [-2435.8, -2831.4],
            [-2431.6, -2826.0],
            [-2426.0, -2822.6],
            [-2412.6, -2839.6],
        ]),
        2,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &wound(outdoors::round(Vec2::new(-2423.5, -2846.5), 2.2, 14)),
        3,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &wound(outdoors::round(Vec2::new(-2433.0, -2847.3), 1.9, 14)),
        3,
    );
    s.lay(tile, Mat::Asphalt, &wound(drive()), 4);
    // Ivy by the side door, and gravel at the foot of the terrace.
    s.lay(
        tile,
        Mat::Ivy,
        &on_map(&[[7.0, 4.0], [8.8, 4.0], [8.8, 7.4], [7.0, 7.4]]),
        3,
    );
    s.lay(
        tile,
        Mat::Buff,
        &on_map(&[[-4.4, 8.5], [-0.4, 8.5], [0.8, 11.0], [-3.4, 11.6]]),
        3,
    );
    let mut dice = Dice(40);
    let [u0, v0, u1, v1] = WALK;
    for i in 0..7 {
        for k in 0..3 {
            let (u, v) = (u0 + (u1 - u0) * k as f32 / 3.0, v0 + (v1 - v0) * i as f32 / 7.0);
            let (du, dv) = (
                (u1 - u0) / 3.0 - 0.05 - 0.05 * dice.roll(),
                (v1 - v0) / 7.0 - 0.05 - 0.06 * dice.roll(),
            );
            s.lay(
                tile,
                if dice.roll() < 0.4 { Mat::Cobble } else { Mat::PaintGrey },
                &on_map(&[[u, v], [u + du, v], [u + du, v + dv], [u, v + dv]]),
                4,
            );
        }
    }
}

fn low_wall() -> Vec<(Vec2, Vec2)> {
    EDGE.windows(2)
        .map(|w| (SITE.at(w[0][0], w[0][1]), SITE.at(w[1][0], w[1][1])))
        .collect()
}

fn crest(a: Vec2, b: Vec2) -> f32 {
    map::ground(a).max(map::ground(b)) + 0.32
}

/// Shrubs: places, how large, and their leaves.
fn shrubs() -> Vec<([f32; 2], f32, Mat)> {
    let (dark, fresh, sage) = (Mat::DarkLeaf, Mat::FreshLeaf, Mat::Ivy);
    vec![
        // Under the windows, and the thicket before the garage's blind wall.
        ([-6.0, -1.2], 0.6, dark),
        ([-5.0, -1.5], 0.7, fresh),
        ([-0.6, -2.7], 0.5, fresh),
        ([-1.8, -1.4], 0.45, dark),
        ([2.6, -5.2], 0.5, dark),
        ([3.7, -5.0], 0.75, sage),
        ([5.0, -5.4], 1.1, fresh),
        ([6.6, -5.3], 1.0, fresh),
        ([8.0, -5.2], 0.85, dark),
        ([9.4, -6.0], 0.65, fresh),
        ([10.8, -6.9], 0.5, fresh),
        // By the terrace.
        ([-0.3, 9.4], 0.55, dark),
        ([0.7, 9.2], 0.65, fresh),
        ([1.9, 9.1], 0.6, dark),
        ([-4.4, 8.5], 0.55, dark),
        ([-5.6, 8.4], 0.6, fresh),
        ([-7.0, 8.4], 0.5, dark),
        ([-9.4, 7.0], 0.6, dark),
        ([7.7, 6.3], 0.45, dark),
        ([3.6, 7.9], 0.5, fresh),
        ([5.2, 7.9], 0.55, dark),
        // The gardenia by the garage.
        ([7.6, 4.9], 0.5, dark),
        // Azaleas along the lines of the lot.
        ([-11.0, 1.5], 0.7, dark),
        ([-10.8, -1.5], 0.6, fresh),
        ([-10.6, -4.5], 0.7, dark),
        ([-11.2, 5.0], 0.7, fresh),
        ([-11.0, 9.0], 0.75, dark),
        ([-10.8, 13.0], 0.7, fresh),
        ([-10.9, 17.0], 0.7, dark),
        ([16.2, 1.6], 0.75, dark),
        ([16.0, 4.8], 0.8, fresh),
        ([16.2, 8.0], 0.7, dark),
        ([16.1, 11.2], 0.8, dark),
        ([16.0, 14.6], 0.7, fresh),
        ([16.2, 18.4], 0.8, dark),
    ]
}

const LAMP: [f32; 2] = [8.5, 3.6];
/// The urn by the front door, and the pot at the top of the terrace's steps.
const POTS: [([f32; 2], f32, f32); 2] = [([2.45, -0.15], 31.2, 0.2), ([-1.35, 7.25], TERRACE, 0.17)];
/// The seat of iron slats against the wing: `[u, v]` of its two ends.
const SEAT: [f32; 4] = [2.18, -3.3, 2.72, -1.7];
/// The ladder to the deck: how far out from the dining room's wall, its foot and its head along `v`.
const LADDER: [f32; 4] = [-1.62, -1.06, 7.45, 5.95];

/// The wrought iron table on the terrace.
const TABLE: [f32; 4] = [-3.3, 5.0, -2.2, 5.6];

pub fn build(m: &mut Model) {
    let [u0, v0, u1, v1] = SLATES;
    m.floor(
        wound(SITE.plan([u0 + 0.23, v0, u1, v1 - 0.23])),
        TERRACE,
        0.7,
        Mat::PaintGrey,
        Mat::RedBrick,
    );
    for r in [[u0, v0, u0 + 0.23, v1], [u0 + 0.23, v1 - 0.23, u1, v1]] {
        m.floor(wound(SITE.plan(r)), TERRACE, 0.7, Mat::RedBrick, Mat::RedBrick);
    }
    steps(
        m,
        SITE.at(DOWN[1][0], DOWN[1][1]),
        SITE.at(DOWN[0][0], DOWN[0][1]),
        1.7,
        [map::ground(SITE.at(DOWN[1][0], DOWN[1][1])).min(TERRACE - 0.3), TERRACE],
        Mat::RedBrick,
    );
    m.floor(wound(SITE.plan(STOOP)), 31.2, 0.5, Mat::RedBrick, Mat::RedBrick);
    m.floor(wound(SITE.plan(TREAD)), 31.05, 0.4, Mat::RedBrick, Mat::RedBrick);
    m.floor(
        wound(SITE.plan(SIDE_STEP)),
        LANDING - 0.16,
        0.5,
        Mat::RedBrick,
        Mat::RedBrick,
    );
    let way = |u: f32, v: f32| {
        let t = SITE.turned(Vec2::new(u, v));
        Vec2::new(t.x, t.z)
    };
    for ([u, v], ahead) in [
        ([-3.9, 6.2], way(1.0, -0.4)),
        ([-1.9, 6.9], way(-0.6, -1.0)),
        ([-5.6, 6.7], way(0.5, -1.0)),
    ] {
        crate::city::world::furniture::chair(m, SITE.at(u, v), ahead.normalize(), TERRACE, Mat::Cream, Mat::Metal);
    }
    m.light(
        SITE.at(LAMP[0], LAMP[1]),
        map::ground(SITE.at(LAMP[0], LAMP[1])) + 2.05,
        9_000.0,
        6.0,
    );
}

pub fn draw(s: &mut Scene) {
    for ([u, v], size, leaf) in shrubs() {
        shrub(s, SITE.at(u, v), size, leaf);
    }
    edge(s);
    terrace(s);
    ladder(s);
    stoop(s);
    // The lamp on its post by the drive.
    let p = SITE.at(LAMP[0], LAMP[1]);
    let y = map::ground(p);
    let q = p.to_array();
    drum(s, BLACK, q, (y - 0.05, 0.07), (y + 0.3, 0.045), 10, 0.0);
    drum(s, BLACK, q, (y + 0.3, 0.035), (y + 1.9, 0.035), 10, 0.0);
    drum(s, M(Mat::LitGlass), q, (y + 1.92, 0.07), (y + 2.18, 0.12), 6, 0.0);
    drum(s, BLACK, q, (y + 2.18, 0.15), (y + 2.32, 0.02), 6, 0.0);
    // The electric meter on the corner of the kitchen.
    let f = SITE.right(right_of(1060.0));
    slab(s, C(0x9a9d9b), f, [6.35, 6.62], [31.1, 31.6], [0.02, 0.13]);
    slab(s, C(0x8b8e8c), f, [6.46, 6.51], [31.6, 34.2], [0.02, 0.06]);
}

/// The low wall of brick by the drive.
fn edge(s: &mut Scene) {
    for (a, b) in low_wall() {
        let (d, long, top) = ((b - a).normalize(), a.distance(b), crest(a, b));
        let along = Vec3::new(d.x, 0.0, d.y);
        let mid = Vec3::new((a.x + b.x) / 2.0, 0.0, (a.y + b.y) / 2.0);
        block(
            s,
            BRICK,
            mid + Vec3::Y * (top + 28.9) / 2.0,
            along,
            Vec3::new(long + 0.1, top - 28.9, 0.22),
        );
        block(
            s,
            C(0x7b4d3d),
            mid + Vec3::Y * (top + 0.035),
            along,
            Vec3::new(long + 0.14, 0.07, 0.27),
        );
    }
}

fn terrace(s: &mut Scene) {
    // Slates of many sizes in a border of brick on its edge.
    let [u0, v0, u1, v1] = SLATES;
    let mut dice = Dice(1790);
    let y = TERRACE + 0.012;
    let inks = [C(0x5b626a), C(0x666b6e), C(0x6d6a72), C(0x565f62), C(0x74736f)];
    let mut v = v0 + 0.02;
    while v < v1 - 0.4 {
        let deep = if v1 - 0.25 - v < 0.75 {
            v1 - 0.25 - v
        } else {
            0.35 + 0.3 * dice.roll()
        };
        let mut u = u0 + 0.25;
        while u < u1 - 0.02 {
            let left = u1 - 0.02 - u;
            let wide = if left < 0.9 { left } else { 0.4 + 0.45 * dice.roll() };
            SITE.level(
                s,
                inks[(dice.roll() * 5.0) as usize % 5],
                &[
                    [u, v],
                    [u + wide - 0.02, v],
                    [u + wide - 0.02, v + deep - 0.02],
                    [u, v + deep - 0.02],
                ],
                y,
                true,
            );
            u += wide;
        }
        v += deep;
    }
    let [u0, v0, u1, v1] = TABLE;
    SITE.cuboid(s, BLACK, [u0, u1], [TERRACE + 0.68, TERRACE + 0.71], [v0, v1]);
    for u in [u0 + 0.05, u1 - 0.05] {
        for v in [v0 + 0.05, v1 - 0.05] {
            SITE.cuboid(
                s,
                BLACK,
                [u - 0.015, u + 0.015],
                [TERRACE + 0.012, TERRACE + 0.68],
                [v - 0.015, v + 0.015],
            );
        }
    }
    for p in POTS {
        pot(s, p);
    }
}

fn pot(s: &mut Scene, ([u, v], y, size): ([f32; 2], f32, f32)) {
    let p = SITE.at(u, v).to_array();
    lathe(
        s,
        C(0x9a7a5c),
        p,
        &[
            (y + 0.012, size * 0.6),
            (y + size, size),
            (y + size * 1.7, size * 0.8),
            (y + size * 1.9, size * 0.95),
        ],
        14,
        0.0,
    );
    s.mat(Mat::DarkLeaf)
        .tuft(Vec3::new(p[0], y + size * 2.6, p[1]), Vec3::splat(size * 1.3));
}

/// Two boards with open treads, as steep as a ladder.
fn ladder(s: &mut Scene) {
    let [u0, u1, foot, head] = LADDER;
    let top = REAR + 0.02;
    for u in [u0, u1 - 0.05] {
        beam(
            s,
            BOARD,
            SITE.p3(u + 0.025, TERRACE + 0.05, foot),
            SITE.p3(u + 0.025, top, head),
            [0.05, 0.22],
        );
    }
    for i in 1..12 {
        let t = i as f32 / 12.0;
        let (v, y) = (foot + (head - foot) * t, TERRACE + 0.05 + (top - TERRACE) * t);
        SITE.cuboid(
            s,
            C(0x7a665a),
            [u0 + 0.05, u1 - 0.05],
            [y - 0.02, y + 0.02],
            [v - 0.09, v + 0.09],
        );
    }
    beam(
        s,
        CASING,
        SITE.p3(u0 - 0.02, TERRACE + 0.95, foot - 0.03),
        SITE.p3(u0 - 0.02, top + 0.85, head - 0.03),
        [0.045, 0.09],
    );
    for (v, y) in [
        (foot - 0.06, TERRACE + 0.1),
        ((foot + head) / 2.0, (TERRACE + top) / 2.0),
        (head + 0.04, top),
    ] {
        SITE.cuboid(
            s,
            CASING,
            [u0 - 0.045, u0 - 0.002],
            [y, y + 0.9],
            [v - 0.035, v + 0.035],
        );
    }
}

/// The seat of iron slats by the door, and a wreath of vines.
fn stoop(s: &mut Scene) {
    let [u0, v0, u1, v1] = SEAT;
    let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    for v in [v0 + 0.06, v1 - 0.06] {
        for u in [u0 + 0.05, u1 - 0.06] {
            SITE.cuboid(
                s,
                BLACK,
                [u - 0.02, u + 0.02],
                [y - 0.05, y + if u > u0 + 0.2 { 0.85 } else { 0.6 }],
                [v - 0.02, v + 0.02],
            );
        }
        SITE.cuboid(
            s,
            BLACK,
            [u0 + 0.03, u1 - 0.04],
            [y + 0.6, y + 0.63],
            [v - 0.025, v + 0.025],
        );
    }
    for i in 0..6 {
        let u = u0 + 0.04 + 0.075 * i as f32;
        SITE.cuboid(s, BLACK, [u, u + 0.05], [y + 0.4, y + 0.42], [v0 + 0.08, v1 - 0.08]);
        let h = y + 0.46 + 0.07 * i as f32;
        SITE.cuboid(s, BLACK, [u1 - 0.07, u1 - 0.05], [h, h + 0.045], [v0 + 0.08, v1 - 0.08]);
    }
    let f = SITE.facing(in_from(640.0));
    ring(
        s,
        C(0x5a4a34),
        f,
        [right_of(660.0), MAIN + 0.95],
        0.16,
        0.25,
        [0.02, 0.05],
    );
}
