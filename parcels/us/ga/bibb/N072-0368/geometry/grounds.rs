//! The grounds: the porch and its steps, the drive, the carport, the lawn, the plants and the pool. Places are `[u, v]`
//! unless they are on the map.

use super::*;
use outdoors::{shrub, steps};

/// The surveyed ground every five metres from here.
const CORNER: Vec2 = Vec2::new(-4820.0, 2005.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 9]; 11] = [
    [41.85, 41.68, 41.46, 41.47, 41.32, 41.12, 41.11, 41.04, 40.85],
    [42.15, 41.95, 42.05, 41.68, 41.62, 41.52, 41.42, 41.18, 41.22],
    [42.32, 42.38, 42.30, 41.95, 41.72, 41.62, 41.62, 41.59, 41.24],
    [42.51, 42.50, 42.40, 42.36, 42.14, 41.95, 41.76, 41.85, 41.53],
    [42.95, 42.60, 42.55, 42.52, 42.46, 42.40, 41.93, 41.81, 41.78],
    [43.30, 42.91, 42.75, 42.62, 42.62, 42.58, 42.24, 42.11, 42.08],
    [43.46, 43.28, 43.14, 42.95, 42.80, 42.80, 42.80, 42.41, 42.31],
    [43.86, 43.66, 43.57, 43.54, 43.20, 43.10, 42.95, 42.71, 42.57],
    [43.87, 43.92, 43.93, 43.72, 43.46, 43.41, 43.35, 43.28, 42.90],
    [44.32, 44.25, 44.35, 44.24, 44.10, 43.83, 43.68, 43.58, 43.24],
    [44.96, 44.70, 44.50, 44.47, 44.35, 44.21, 44.04, 43.75, 43.68],
];

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

/// The porch, and the bed along the drive that its wall holds up.
const PORCH: [f32; 4] = [-0.3, -1.42, 2.95, 0.0];
pub const STOOP: f32 = FLOOR - 0.06;
const BED: [f32; 4] = [-0.98, 0.1, 0.0, 7.0];
const BANK: f32 = FLOOR - 0.12;
/// How far the steps go toward the drive.
const RUN: f32 = 0.86;

fn drive() -> Vec<[f32; 2]> {
    let on = |u: f32, v: f32| SITE.at(u, v).to_array();
    vec![
        [-4814.7, 1999.4],
        [-4812.0, 1997.4],
        [-4808.2, 2003.4],
        on(-3.9, -1.5),
        on(-3.9, 19.8),
        on(0.2, 19.8),
        on(0.2, 12.1),
        on(-1.2, 11.2),
        on(-1.2, -1.5),
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // Dead leaves under the trees behind and at the right, and grass in front.
    s.lay(
        tile,
        Mat::Mulch,
        &[
            [-4818.6, 2015.4],
            [-4803.0, 2008.8],
            [-4774.7, 2051.4],
            [-4788.0, 2060.2],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-4822.6, 2006.4],
            [-4812.3, 2000.4],
            SITE.at(-1.2, -1.5).to_array(),
            SITE.at(-1.0, 0.1).to_array(),
            SITE.at(9.6, 0.1).to_array(),
            [-4824.0, 2008.0],
        ],
        2,
    );
    s.lay(tile, Mat::Concrete, &drive(), 3);
}

/// Shrubs, in the places of the photos and the aerial photo: on the map, their size and their leaves.
fn shrubs() -> Vec<([f32; 2], f32, Mat)> {
    let on = |u: f32, v: f32| SITE.at(u, v).to_array();
    let (dark, fresh) = (Mat::DarkLeaf, Mat::FreshLeaf);
    vec![
        (on(7.55, -0.85), 0.62, dark),
        (on(8.45, -0.8), 0.7, dark),
        (on(9.2, -0.95), 0.5, fresh),
        (on(10.4, 0.4), 0.8, fresh),
        (on(10.6, 2.6), 0.7, dark),
        (on(10.5, 5.4), 0.75, dark),
        (on(10.7, 8.2), 0.8, fresh),
        (on(7.4, 8.8), 0.6, dark),
        ([-4813.4, 2001.6], 0.35, fresh),
        ([-4814.6, 2002.4], 0.3, dark),
        (on(8.5, 13.2), 0.8, fresh),
        (on(8.6, 17.4), 0.8, dark),
        (on(-4.7, 9.4), 0.6, dark),
        (on(-4.8, 14.6), 0.7, fresh),
    ]
}

/// Plants with leaves like swords: places, heights of the ground they stand on or `None` for the lawn, and their size.
const SPIKES: [([f32; 2], f32); 4] = [
    ([0.32, -1.72], 0.42),
    ([2.55, -1.72], 0.42),
    ([9.75, -2.3], 0.55),
    ([-0.5, 1.0], 0.36),
];
/// Pots along the front of the porch: places, their size, the colour of the pot, and the leaves.
const POTS: [([f32; 2], f32, Ink, Mat); 4] = [
    ([1.12, -1.7], 0.17, C(0x34332f), Mat::DarkLeaf),
    ([1.75, -1.7], 0.17, C(0x8d8f88), Mat::DarkLeaf),
    ([3.3, -0.4], 0.18, C(0x34332f), Mat::Sage),
    ([2.55, -0.45], 0.15, C(0x7d8a2f), Mat::FreshLeaf),
];
/// The dish, on the lawn.
const DISH: [f32; 2] = [8.7, -4.0];
const POOL: [f32; 2] = [-4797.5, 2036.0];
/// The posts at the open side of the carport.
const POSTS: [[f32; 2]; 4] = [[0.44, 12.15], [0.44, 14.65], [0.44, 17.15], [0.44, 19.65]];

/// The railings of the porch, and their feet: from and to, and the height of the floor at each end.
fn rails() -> [([f32; 2], [f32; 2], [f32; 2]); 4] {
    let low = STOOP - 0.5;
    [
        ([-0.26, -1.38], [2.91, -1.38], [STOOP, STOOP]),
        ([2.91, -1.38], [2.91, -0.75], [STOOP, STOOP]),
        ([-0.3 - RUN, -1.38], [-0.26, -1.38], [low, STOOP]),
        ([-0.3 - RUN, -0.12], [-0.26, -0.12], [low, STOOP]),
    ]
}

/// A stand of wooden shelves by the front wall.
const SHELF: [f32; 4] = [6.05, -0.5, 6.6, -0.14];

pub fn build(m: &mut Model) {
    m.floor(
        area([PORCH[0], PORCH[1], PORCH[2], 0.05]),
        STOOP,
        0.16,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.show(
        Mat::Concrete,
        area([PORCH[0], PORCH[1] + 0.02, PORCH[2] - 0.02, PORCH[3] - 0.01]),
        41.5,
        STOOP - 0.16,
    );
    steps(
        m,
        SITE.at(PORCH[0] - RUN, -0.75),
        SITE.at(PORCH[0], -0.75),
        1.3,
        [STOOP - 0.64, STOOP],
        Mat::Concrete,
    );
    // The bed by the drive, with the concrete wall that holds it.
    m.floor(area(BED), BANK, 0.1, Mat::Mulch, Mat::Dirt);
    let [u0, v0, _, v1] = BED;
    m.floor(
        area([u0 - 0.16, v0, u0, v1 + 0.16]),
        BANK + 0.05,
        1.3,
        Mat::Stone,
        Mat::Stone,
    );
    m.floor(
        area([u0, v1, -0.01, v1 + 0.16]),
        BANK + 0.047,
        1.3,
        Mat::Stone,
        Mat::Stone,
    );
    let street = SITE.turned(Vec2::NEG_Y);
    m.sign(
        "3498",
        Mat::Metal,
        SITE.at(0.5, -0.012),
        FLOOR + 1.62,
        Vec2::new(street.x, street.z),
        0.013,
    );
    // The step at the back door, and what fills the way to the carport.
    m.floor(
        area([2.9, 10.85, 4.5, 12.1]),
        FLOOR - 0.05,
        0.16,
        Mat::Concrete,
        Mat::Concrete,
    );
}

fn railing(s: &mut Scene, a: [f32; 2], b: [f32; 2], y: [f32; 2]) {
    let place = |t: f32, up: f32| {
        let p = SITE.at(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
        Vec3::new(p.x, y[0] + (y[1] - y[0]) * t + up, p.y)
    };
    let long = Vec2::from(a).distance(Vec2::from(b));
    let along = (place(1.0, 0.0) - place(0.0, 0.0)).with_y(0.0).normalize();
    let count = (long / 0.125).round().max(1.0) as usize;
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let thick = if i == 0 || i == count { 0.03 } else { 0.014 };
        block(s, IRON_BLACK, place(t, 0.44), along, Vec3::new(thick, 0.88, thick));
    }
    for up in [0.1, 0.88] {
        beam(s, IRON_BLACK, place(0.0, up), place(1.0, up), 0.028);
    }
}

/// A straight bar between two places, at any slope.
fn beam(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, thick: f32) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X) * thick / 2.0;
    let up = side.cross(along).normalize() * thick / 2.0;
    let around = [side + up, side - up, -side - up, up - side];
    for i in 0..4 {
        let (p, q) = (around[i], around[(i + 1) % 4]);
        let corners = [a + p, b + p, b + q, a + q];
        sheet3(s, paint, &corners, a + (p + q) * 1000.0);
    }
}

/// A plant of stiff leaves that stand out from one place.
fn spikes(s: &mut Scene, p: Vec2, y: f32, size: f32) {
    for i in 0..18 {
        let turn = i as f32 * 2.4;
        let lean = 0.25 + 0.75 * (i % 6) as f32 / 6.0;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let foot = Vec3::new(p.x, y, p.y);
        let tip = foot + (out * lean + Vec3::Y * (1.25 - lean * 0.6)) * size;
        let wide = out.cross(Vec3::Y) * 0.028;
        for way in [500.0, -500.0] {
            sheet3(
                s,
                M(if i % 3 == 0 { Mat::Sage } else { Mat::FreshLeaf }),
                &[foot - wide, foot + wide, tip],
                foot + (Vec3::Y - out * 0.8) * way,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    for (p, size, leaf) in shrubs() {
        shrub(s, p.into(), size, leaf);
    }
    for (a, b, y) in rails() {
        railing(s, a, b, y);
    }
    for ([u, v], size) in SPIKES {
        let p = SITE.at(u, v);
        spikes(s, p, if u < 0.0 { BANK } else { map::ground(p) }, size);
    }
    for ([u, v], size, pot, leaf) in POTS {
        let p = SITE.at(u, v);
        let y = if v > -1.4 && u < 2.9 {
            STOOP
        } else {
            map::ground(p) - 0.02
        };
        drum(s, pot, p.to_array(), (y, size * 0.75), (y + size * 1.7, size), 12, 0.0);
        let soil = y + size * 1.7;
        for i in 0..14 {
            let turn = i as f32 * 2.4;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let foot = Vec3::new(p.x, soil, p.y);
            let middle = foot + (out * (0.6 + 0.07 * (i % 5) as f32) + Vec3::Y * 1.5) * size;
            let tip = foot + (out * 1.35 + Vec3::Y * (0.8 + 0.12 * (i % 4) as f32)) * size;
            let wide = out.cross(Vec3::Y) * size * 0.3;
            for way in [500.0, -500.0] {
                sheet3(
                    s,
                    M(leaf),
                    &[foot, middle - wide, tip, middle + wide],
                    foot + Vec3::Y * way,
                );
            }
        }
    }
    awning(s);
    front(s);
    dish(s);
    carport(s);
    pool(s);
    cooler(s);
}

/// The ribbed metal awning over the front door, with a scalloped edge.
fn awning(s: &mut Scene) {
    let ([a, b], [high, low], out) = ([0.2, 3.12], [FLOOR + 2.42, FLOOR + 2.12], 1.12);
    let f = SITE.facing(0.0);
    let count = 24;
    let wide = (b - a) / count as f32;
    let (white, shade) = (C(0xe2e3dd), C(0xbfc1bb));
    for i in 0..count {
        let (p, q) = (a + wide * i as f32, a + wide * (i + 1) as f32);
        let ink = if i % 2 == 0 { white } else { shade };
        let up = if i % 2 == 0 { 0.012 } else { 0.0 };
        let sheet = [
            f.p(p, high + up, 0.02),
            f.p(q, high + up, 0.02),
            f.p(q, low + up, out),
            f.p(p, low + up, out),
        ];
        sheet3(s, ink, &sheet, sheet[0] + Vec3::Y * 500.0);
        let below = sheet.map(|v| v - Vec3::Y * (0.012 + up));
        sheet3(s, shade, &below, below[0] - Vec3::Y * 500.0);
        let edge = [
            [p, low + up],
            [q, low + up],
            [q, low - 0.13],
            [(p + q) / 2.0, low - 0.17],
            [p, low - 0.13],
        ];
        poly(s, ink, f, &edge, out);
        let back = Face::new(f.p(0.0, 0.0, out - 0.004), -f.out);
        poly(s, shade, back, &edge.map(|[u, y]| [-u, y]), 0.0);
    }
    for (u, side) in [(a, SITE.left(a)), (b, SITE.right(b))] {
        let turn = if u == a { 1.0 } else { -1.0 };
        let shape = [
            [0.02 * turn, high],
            [out * turn, low],
            [out * turn, low - 0.13],
            [0.02 * turn, high - 0.18],
        ];
        for (face, way) in [(side, 1.0), (Face::new(side.p(0.0, 0.0, -0.004), -side.out), -1.0)] {
            poly(s, white, face, &shape.map(|[x, y]| [x * way, y]), 0.0);
        }
    }
    // The bars that hold it.
    for u in [a + 0.1, b - 0.1] {
        beam(
            s,
            white,
            f.p(u, high - 0.42, 0.01),
            f.p(u, low - 0.02, out - 0.12),
            0.025,
        );
    }
}

/// The house's number, the wires of the power company on the gable, and a stand of shelves.
fn front(s: &mut Scene) {
    let f = SITE.facing(-0.2);
    slab(
        s,
        C(0x4a3527),
        f,
        [4.6, 4.68],
        [SOFFIT + 0.85, SOFFIT + 1.45],
        [0.0, 0.06],
    );
    for y in [0.92, 1.13, 1.34] {
        slab(
            s,
            C(0xcfcbbd),
            f,
            [4.61, 4.67],
            [SOFFIT + y - 0.03, SOFFIT + y + 0.03],
            [0.06, 0.13],
        );
    }
    let pole = Vec2::new(-4807.35, 1994.65);
    let (from, to) = (
        Vec3::new(pole.x, map::ground(pole) + 7.9, pole.y),
        f.p(4.64, SOFFIT + 1.13, 0.13),
    );
    let at = |t: f32| from.lerp(to, t) - Vec3::Y * 2.4 * t * (1.0 - t);
    for i in 0..14 {
        beam(s, IRON_BLACK, at(i as f32 / 14.0), at((i + 1) as f32 / 14.0), 0.022);
    }
    let wall = SITE.facing(0.0);
    for (u, y) in [
        (6.3, [FLOOR + 0.35, SOFFIT - 0.25]),
        (6.95, [FLOOR + 0.3, SOFFIT - 0.12]),
    ] {
        slab(s, IRON_BLACK, wall, [u - 0.008, u + 0.008], y, [0.0, 0.014]);
    }
    let [u0, v0, u1, v1] = SHELF;
    let ground = map::ground(SITE.at(6.3, -0.3)) - 0.03;
    for (u, v) in [(u0, v0), (u1 - 0.06, v0), (u0, v1 - 0.06), (u1 - 0.06, v1 - 0.06)] {
        SITE.cuboid(s, C(0x6b4427), [u, u + 0.06], [ground, FLOOR + 0.74], [v, v + 0.06]);
    }
    for y in [0.1, 0.42, 0.74] {
        SITE.cuboid(
            s,
            C(0x7a5030),
            [u0 - 0.02, u1 + 0.02],
            [FLOOR + y, FLOOR + y + 0.03],
            [v0 - 0.02, v1 + 0.02],
        );
    }
}

/// The large dish on its post.
fn dish(s: &mut Scene) {
    let p = SITE.at(DISH[0], DISH[1]);
    let ground = map::ground(p);
    drum(
        s,
        C(0x7f8b90),
        p.to_array(),
        (ground - 0.1, 0.045),
        (ground + 1.25, 0.045),
        10,
        0.0,
    );
    let middle = Vec3::new(p.x, ground + 1.5, p.y);
    let look = Vec3::new(-0.55, 0.75, 0.45).normalize();
    let side = look.cross(Vec3::Y).normalize();
    let up = side.cross(look);
    let ring = |r: f32, d: f32, i: usize| {
        let t = i as f32 * std::f32::consts::TAU / 24.0;
        middle + (side * t.cos() * 1.1 + up * t.sin()) * r + look * d
    };
    let rings = [(0.0, 0.0), (0.2, 0.012), (0.36, 0.045), (0.5, 0.1)];
    for w in rings.windows(2) {
        for i in 0..24 {
            let corners = [
                ring(w[0].0, w[0].1, i),
                ring(w[0].0, w[0].1, i + 1),
                ring(w[1].0, w[1].1, i + 1),
                ring(w[1].0, w[1].1, i),
            ];
            let corners: Vec<_> = if w[0].0 == 0.0 {
                corners[1..].to_vec()
            } else {
                corners.to_vec()
            };
            sheet3(s, C(0x8a8b6c), &corners, middle + look * 500.0);
            let back: Vec<_> = corners.iter().map(|c| *c - look * 0.012).collect();
            sheet3(s, C(0x6f7058), &back, middle - look * 500.0);
        }
    }
    beam(
        s,
        C(0x7f8b90),
        middle - look * 0.02 - Vec3::Y * 0.02,
        Vec3::new(p.x, ground + 1.2, p.y),
        0.09,
    );
    beam(s, C(0x9a9c98), ring(0.48, 0.09, 18), middle + look * 0.55, 0.022);
    let eye = middle + look * 0.55;
    block(s, C(0xcfd0c8), eye, side.with_y(0.0).normalize(), Vec3::splat(0.09));
}

fn carport(s: &mut Scene) {
    for [u, v] in POSTS {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.05, u + 0.05],
            [YARD - 0.3, YARD + 2.06],
            [v - 0.05, v + 0.05],
        );
    }
    SITE.cuboid(s, WHITE, [0.37, 0.51], [YARD + 2.06, YARD + 2.2], [12.06, 19.74]);
    SITE.cuboid(s, C(0x9b9684), [3.66, 3.78], [YARD + 2.5, YARD + 2.72], [12.14, 19.66]);
}

/// The round pool of blue steel that stands on the ground behind.
fn pool(s: &mut Scene) {
    let y = map::ground(POOL.into());
    drum(s, C(0x3c7fae), POOL, (y - 0.3, 1.86), (y + 1.1, 1.86), 24, 0.0);
    drum(s, C(0xd5dbdc), POOL, (y + 1.1, 1.95), (y + 1.14, 1.95), 24, 0.0);
    drum(s, C(0x2f8fa6), POOL, (y + 1.14, 1.8), (y + 1.146, 1.8), 24, 0.0);
    for i in 0..12 {
        let turn = i as f32 * std::f32::consts::TAU / 12.0;
        let p = Vec2::from(POOL) + Vec2::new(turn.cos(), turn.sin()) * 1.89;
        block(
            s,
            C(0xd5dbdc),
            Vec3::new(p.x, y + 0.5, p.y),
            Vec3::new(-turn.sin(), 0.0, turn.cos()),
            Vec3::new(0.12, 1.2, 0.07),
        );
    }
}

fn cooler(s: &mut Scene) {
    SITE.cuboid(
        s,
        C(0xc8c5b6),
        [-0.32, 0.03],
        [FLOOR + 1.235, FLOOR + 1.6],
        [5.02, 5.48],
    );
    let f = SITE.left(-0.32);
    for i in 0..7 {
        let y = FLOOR + 1.27 + 0.045 * i as f32;
        slab(s, C(0x8f8c80), f, [-5.45, -5.05], [y, y + 0.02], [0.0, 0.005]);
    }
}
