//! The long low row of offices, 1044 Washington Avenue. Its insides are left out.

use super::*;
use crate::city::world::poplar_parks::lettering;

pub const GREY: Ink = C(0xa9a59e);
const PALE: Ink = C(0xb6b2ab);
const SHADE: Ink = C(0x26282b);
const GLASS: Ink = M(Mat::Glass);
const BLIND: Ink = C(0xa3a9ad);

const LOW: f32 = 34.9;
const HIGH: f32 = 35.95;
/// The front of the western wing, of the higher part, and of the eastern wing, which stands far back.
const NEAR: f32 = 7.7;
const PROUD: f32 = 7.2;
const FAR: f32 = 15.5;
/// The higher part, from the west to the east. Its roof goes on over a porch at the eastern side.
const PORCH: [f32; 3] = [-22.3, -32.2, -33.8];
const END: f32 = -46.3;
const YARD: f32 = -6.2;

/// Each part: its outline, and the top of its walls.
pub const PARTS: [(&[[f32; 2]], f32); 4] = [
    (&[[PORCH[0], NEAR], [0.0, NEAR], [0.0, FAR], [PORCH[0], FAR]], LOW),
    (
        &[[PORCH[1], PROUD], [PORCH[0], PROUD], [PORCH[0], FAR], [PORCH[1], FAR]],
        HIGH,
    ),
    (&[[-27.4, FAR], [YARD, FAR], [YARD, 28.2], [-27.4, 28.2]], LOW),
    (&[[END, FAR], [-27.4, FAR], [-27.4, 35.0], [-49.8, 31.0]], LOW),
];
/// The column under the corner of the porch, as `[u0, v0, u1, v1]`.
pub const COLUMN: [f32; 4] = [-33.8, PROUD, -32.95, 8.05];
/// Machines on the roof: place, and size along and across.
const MACHINES: [([f32; 2], [f32; 2]); 6] = [
    ([-743.4, 449.1], [0.8, 0.8]),
    ([-742.2, 448.7], [0.8, 0.8]),
    ([-737.7, 448.1], [1.4, 1.2]),
    ([-725.2, 447.9], [2.1, 1.4]),
    ([-713.3, 454.1], [2.0, 1.4]),
    ([-703.6, 452.6], [2.0, 1.4]),
];
const PIPE: [[f32; 2]; 5] = [
    [-740.9, 449.7],
    [-721.7, 453.8],
    [-712.7, 455.8],
    [-706.7, 456.9],
    [-700.4, 457.5],
];

/// The foot of the front here.
const GROUND: f32 = 31.15;
/// The same before the eastern wing, where the car park is higher.
const HIGHER: f32 = 31.8;

/// Walls with a pale band along their top, and flat pilasters.
fn wing(s: &mut Scene, f: Face, [a, b]: [f32; 2], pilasters: &[f32]) {
    slab(s, GREY, f, [a, b], [FOOT, LOW - 0.02], [-0.2, 0.0]);
    slab(s, PALE, f, [a, b], [LOW - 0.75, LOW - 0.08], [0.0, 0.09]);
    slab(
        s,
        PALE,
        f,
        [a - 0.02, b + 0.02],
        [LOW - 0.08, LOW + 0.04],
        [-0.24, 0.14],
    );
    for &u in pilasters {
        slab(s, PALE, f, [u - 0.3, u + 0.3], [FOOT, LOW - 0.75], [0.0, 0.075]);
    }
}

/// A dark door of glass under an awning, with a lantern at each side. `foot` is the ground before it.
fn entrance(s: &mut Scene, f: Face, u: f32, foot: f32) {
    slab(
        s,
        SHADE,
        f,
        [u - 0.62, u + 0.62],
        [foot - 0.15, foot + 2.4],
        [0.0, 0.03],
    );
    for way in [-1.0, 1.0] {
        slab(
            s,
            GLASS,
            f,
            [u + way * 0.29 - 0.22, u + way * 0.29 + 0.22],
            [foot + 0.35, foot + 2.25],
            [0.0, 0.037],
        );
        wall_lantern(s, f, u + way * 1.15, foot + 2.35);
    }
    cloth(
        s,
        SHADE,
        f,
        [u - 0.95, u + 0.95],
        [foot + 3.0, foot + 2.45, foot + 2.35],
        0.85,
    );
}

fn pane(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], blind: bool) {
    slab(
        s,
        SHADE,
        f,
        [a - 0.07, b + 0.07],
        [low - 0.07, high + 0.07],
        [0.0, 0.03],
    );
    slab(
        s,
        if blind { BLIND } else { GLASS },
        f,
        [a, b],
        [low, high],
        [0.0, 0.037],
    );
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    let near = site.facing(NEAR);
    wing(s, near, [PORCH[0], 0.0], &[-21.9, -14.6, -7.4, -0.4]);
    for u in [-19.4, -11.6, -4.6] {
        entrance(s, near, u, GROUND);
    }
    for u in [-17.0, -9.3, -2.2] {
        pane(s, near, [u - 0.45, u + 0.45], [GROUND + 0.5, GROUND + 2.35], false);
    }
    for u in [-15.4, -8.2] {
        slab(
            s,
            SHADE,
            near,
            [u - 0.06, u + 0.06],
            [GROUND - 0.1, LOW - 0.8],
            [0.0, 0.075],
        );
        slab(
            s,
            SHADE,
            near,
            [u - 0.14, u + 0.14],
            [LOW - 0.95, LOW - 0.72],
            [0.0, 0.16],
        );
    }
    let words = |s: &mut Scene, f: Face, text: &str, middle: f32, y: f32, tall: f32, d: f32| {
        let long = text.len() as f32 * 0.8 * tall;
        lettering(s, 0x2b2d30, text, tall, 0.05, |x, h| {
            f.p(middle - long / 2.0 + x, y + tall - h, d)
        });
    };
    words(s, near, "1044", -8.6, LOW - 0.6, 0.36, 0.1);
    higher(s);
    let front = site.facing(PROUD);
    words(s, front, "COLLEGE HILL COMMONS", -27.2, HIGH - 0.62, 0.38, 0.065);
    // The eastern wing.
    let far = site.facing(FAR);
    wing(s, far, [END, PORCH[1]], &[END + 0.35, -40.6, -34.2]);
    for u in [-44.4, -36.2] {
        entrance(s, far, u, HIGHER);
    }
    for u in [-41.9, -39.2] {
        pane(s, far, [u - 0.65, u + 0.65], [HIGHER + 0.45, HIGHER + 2.25], true);
    }
    words(s, far, "1044", -39.4, LOW - 0.6, 0.36, 0.1);
    // The ends and the back, mostly in the hill.
    let corners = [
        [END, FAR],
        [-49.8, 31.0],
        [-27.4, 35.0],
        [-27.4, 28.2],
        [YARD, 28.2],
        [YARD, FAR],
    ];
    for w in corners.windows(2) {
        // Seen from outside, they run from right to left.
        let (f, half) = site.between(w[1], w[0]);
        slab(s, GREY, f, [-half, half], [FOOT, LOW - 0.02], [-0.2, 0.0]);
        slab(s, PALE, f, [-half, half], [LOW - 0.02, LOW + 0.04], [-0.24, 0.05]);
    }
    roofs(s);
}

/// The higher part: a wide window under an awning in front, and a porch at the side, with a column at its corner.
fn higher(s: &mut Scene) {
    let site = &*SITE;
    let [west, inner, east] = PORCH;
    let (front, side) = (site.facing(PROUD), site.left(inner));
    slab(s, GREY, front, [inner, west], [FOOT, HIGH - 0.9], [-0.2, 0.0]);
    slab(s, GREY, side, [-FAR, -PROUD], [FOOT, HIGH - 0.9], [-0.2, 0.0]);
    slab(s, GREY, site.right(west), [PROUD, FAR], [FOOT, HIGH - 0.9], [-0.2, 0.0]);
    // The roof with its thick edge.
    site.cuboid(
        s,
        PALE,
        [east, west],
        [HIGH - 0.9, HIGH - 0.06],
        [PROUD - 0.05, FAR + 0.02],
    );
    site.cuboid(
        s,
        PALE,
        [east - 0.12, west + 0.12],
        [HIGH - 0.06, HIGH + 0.05],
        [PROUD - 0.17, FAR + 0.05],
    );
    let [u0, v0, u1, v1] = COLUMN;
    site.cuboid(s, PALE, [u0, u1], [FOOT, HIGH - 0.9], [v0, v1]);
    // Five panes with blinds, between the column and the pilaster.
    for i in 0..5 {
        let u = inner + 1.35 + 1.72 * i as f32;
        pane(s, front, [u - 0.78, u + 0.78], [GROUND + 0.35, GROUND + 2.7], true);
    }
    cloth(
        s,
        SHADE,
        front,
        [inner + 0.35, west - 0.35],
        [HIGH - 1.0, GROUND + 2.95, GROUND + 2.8],
        1.1,
    );
    pane(s, side, [-10.4, -8.3], [GROUND + 0.35, GROUND + 2.7], true);
    slab(
        s,
        SHADE,
        side,
        [-12.7, -11.4],
        [GROUND - 0.15, GROUND + 2.4],
        [0.0, 0.03],
    );
    slab(
        s,
        GLASS,
        side,
        [-12.55, -11.55],
        [GROUND + 0.35, GROUND + 2.25],
        [0.0, 0.037],
    );
    cloth(
        s,
        SHADE,
        side,
        [-13.0, -8.0],
        [HIGH - 1.0, GROUND + 2.95, GROUND + 2.8],
        1.1,
    );
}

fn roofs(s: &mut Scene) {
    let site = &*SITE;
    let white = C(0xd9d5cd);
    let level = |s: &mut Scene, corners: &[[f32; 2]], y: f32| site.level(s, white, corners, y, true);
    let y = LOW - 0.15;
    level(
        s,
        &[
            [PORCH[0], NEAR + 0.2],
            [-0.02, NEAR + 0.2],
            [-0.02, FAR],
            [PORCH[0], FAR],
        ],
        y,
    );
    level(
        s,
        &[
            [-27.4, FAR + 0.06],
            [YARD - 0.2, FAR + 0.06],
            [YARD - 0.2, 28.0],
            [-27.4, 28.0],
        ],
        y,
    );
    level(
        s,
        &[[END + 0.2, FAR + 0.2], [-27.4, FAR + 0.2], [-27.4, 34.8], [-49.5, 30.8]],
        y - 0.003,
    );
    level(
        s,
        &[[PORCH[2], PROUD], [PORCH[0], PROUD], [PORCH[0], FAR], [PORCH[2], FAR]],
        HIGH + 0.056,
    );
    let (along, grey) = (site.turned(Vec2::X), C(0x8b8c88));
    for ([x, z], [long, wide]) in MACHINES {
        let tall = if long > 1.0 { 1.1 } else { 0.75 };
        block(
            s,
            grey,
            Vec3::new(x, y + tall / 2.0, z),
            along,
            Vec3::new(long, tall, wide),
        );
        block(
            s,
            SHADE,
            Vec3::new(x, y + tall * 0.5, z),
            along,
            Vec3::new(long + 0.02, tall * 0.4, wide * 0.7),
        );
        drum(
            s,
            SHADE,
            [x, z],
            (y + tall, wide * 0.32),
            (y + tall + 0.04, wide * 0.32),
            12,
            0.0,
        );
    }
    for w in PIPE.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let (way, middle) = ((b - a).normalize(), (a + b) / 2.0);
        block(
            s,
            C(0x6a6a68),
            Vec3::new(middle.x, y + 0.14, middle.y),
            Vec3::new(way.x, 0.0, way.y),
            Vec3::new(a.distance(b) + 0.03, 0.06, 0.06),
        );
        for i in 0..(a.distance(b) / 2.2) as usize {
            let p = a + way * (i as f32 * 2.2 + 0.6);
            block(
                s,
                C(0xb9a98a),
                Vec3::new(p.x, y + 0.055, p.y),
                Vec3::new(way.x, 0.0, way.y),
                Vec3::new(0.1, 0.11, 0.3),
            );
        }
    }
}
