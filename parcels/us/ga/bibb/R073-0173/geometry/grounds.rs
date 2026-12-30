//! The lawn, hedges and walks, the stairs, the flag, and the yard on the east side.

use super::*;
use crate::city::world::outdoors::{fence, handrail, steps, up};

pub const POLE: Vec2 = vec2(231.6, -60.3);
const PLAZA: [f32; 4] = [249.3, -73.2, 261.6, -56.9];
const YARD: [f32; 4] = [221.0, -98.0, 236.6, -84.0];
const LOT: [f32; 4] = [272.4, -96.4, 285.0, -57.2];
const FENCE: [Vec2; 3] = [vec2(272.1, -76.2), vec2(272.1, -57.3), vec2(277.7, -57.3)];
/// The landing at the side door, which the ramp comes up to.
const LANDING: [f32; 4] = [236.9, -99.2, WEST, -87.9];
const RAMP: [Vec2; 2] = [vec2(226.6, -98.3), vec2(236.95, -98.3)];

pub fn hedges() -> impl Iterator<Item = [f32; 4]> {
    [
        [240.0, -75.4, 245.4, -74.0],
        [246.4, -74.2, 249.0, -72.8],
        [247.5, -72.6, 249.1, -69.2],
        [261.8, -72.6, 263.4, -69.2],
        [262.6, -74.2, 265.6, -72.8],
        [266.0, -75.4, 270.8, -74.0],
        [236.2, -85.4, 237.5, -78.0],
        [224.0, -64.6, 228.2, -63.3],
        [223.4, -60.2, 224.7, -57.7],
    ]
    .into_iter()
}

pub fn stairs(m: &mut Model) {
    let mat = Mat::Concrete;
    let ground = |p: Vec2| map::ground(p) - 0.02;
    // The front stair, between blocks with a lamp base on each.
    let (foot, head) = (vec2(MIDDLE, -71.9), vec2(MIDDLE, -73.9));
    m.floor(
        rect([MIDDLE - 1.6, PORTICO, MIDDLE + 1.6, head.y + 0.02]),
        SILL,
        0.2,
        mat,
        mat,
    );
    m.show(
        mat,
        rect([MIDDLE - 1.6, PORTICO, MIDDLE + 1.6, head.y]),
        FOOT,
        SILL - 0.2,
    );
    steps(m, foot, head, 3.2, [ground(foot), SILL], mat);
    for way in [-1.0, 1.0] {
        let (a, b) = (MIDDLE + way * 1.6, MIDDLE + way * 2.9);
        m.solid(Mat::Trim, rect([a.min(b), PORTICO, a.max(b), -73.0]), FOOT, SILL - 0.05);
        m.solid(Mat::Trim, rect([a.min(b), -73.0, a.max(b), -72.2]), FOOT, -1.55);
        handrail(
            m,
            foot + Vec2::X * way * 0.72,
            head + Vec2::X * way * 0.72,
            [ground(foot), SILL],
            Mat::Metal,
        );
    }
    // The landing at the side door, its stair to the west, and the ramp.
    let [x0, z0, x1, z1] = LANDING;
    m.floor(rect(LANDING), SILL, 0.2, mat, mat);
    m.show(mat, rect([x0, z0, x1, z1]), FOOT, SILL - 0.2);
    let (foot, head) = (vec2(x0 - 2.0, SIDE_DOOR), vec2(x0, SIDE_DOOR));
    steps(m, foot, head, 2.6, [ground(foot), SILL], mat);
    m.ramp(RAMP[0], RAMP[1], 1.6, ground(RAMP[0]), SILL, 0.15, mat, mat);
    let slope = (SILL - ground(RAMP[0])) / RAMP[0].distance(RAMP[1]);
    for way in [-1.0, 1.0] {
        let side = Vec2::Y * way * 0.76;
        handrail(m, RAMP[0] + side, RAMP[1] + side, [ground(RAMP[0]), SILL], Mat::Metal);
        handrail(
            m,
            foot + Vec2::Y * way * 1.25,
            head + Vec2::Y * way * 1.25,
            [ground(foot), SILL],
            Mat::Metal,
        );
        // The kerb under the rails of the ramp.
        for i in 0..8 {
            let at = |i: i32| RAMP[0].lerp(RAMP[1], i as f32 / 8.0) + Vec2::Y * way * 0.82;
            let high = ground(RAMP[0]) + slope * RAMP[0].distance(RAMP[1]) * i as f32 / 8.0;
            m.solid(mat, Model::band(at(i), at(i + 1), 0.1), FOOT, high + 0.02);
        }
    }
    // Rails round the landing.
    let rail = |m: &mut Model, a: Vec2, b: Vec2| {
        m.solid(Mat::Metal, Model::band(a, b, 0.05), SILL + 0.87, SILL + 0.92);
        let count = (a.distance(b) / 0.16) as usize;
        for i in 0..=count {
            m.show(
                Mat::Metal,
                post_plan(a.lerp(b, i as f32 / count as f32), 0.012),
                SILL,
                SILL + 0.87,
            );
        }
    };
    let x = x0 + 0.08;
    rail(m, vec2(x, -97.5), vec2(x, SIDE_DOOR - 1.3));
    rail(m, vec2(x, SIDE_DOOR + 1.3), vec2(x, z1 - 0.06));
    rail(m, vec2(x, z1 - 0.06), vec2(x1 - 0.2, z1 - 0.06));
    rail(m, vec2(x, z0 + 0.06), vec2(x1 - 0.2, z0 + 0.06));
}

pub fn draw(s: &mut Scene) {
    for [x0, z0, x1, z1] in hedges() {
        // Rounded lumps that run together.
        let long = Vec2::new(x1 - x0, z1 - z0);
        let wide = long.min_element() * 0.4;
        let count = (long.max_element() / 0.8).ceil() as usize;
        for i in 0..count {
            let t = 0.04 + 0.92 * (i as f32 + 0.5) / count as f32;
            let p = if long.x > long.y {
                vec2(x0 + long.x * t, (z0 + z1) / 2.0)
            } else {
                vec2((x0 + x1) / 2.0, z0 + long.y * t)
            };
            s.mat(Mat::FreshLeaf).tuft(up(p, 0.4), Vec3::new(wide, 0.62, wide));
        }
        let y = map::ground(vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0));
        cube(
            s,
            M(Mat::DarkLeaf),
            [x0 + 0.05, x1 - 0.05],
            [y - 0.4, y + 0.78],
            [z0 + 0.05, z1 - 0.05],
        );
    }
    fence(s, &FENCE, 1.8, (0.14, 0.02), Mat::Charcoal);
    flag(s);
}

/// The flag of the United States, and a black one under it.
fn flag(s: &mut Scene) {
    let y = map::ground(POLE);
    let silver = C(0xd3d6d8);
    lathe(
        s,
        silver,
        POLE.into(),
        &[(y - 0.2, 0.11), (y + 3.0, 0.1), (13.4, 0.05)],
        10,
        0.0,
    );
    lathe(
        s,
        C(0xc9a94f),
        POLE.into(),
        &[(13.4, 0.03), (13.46, 0.11), (13.6, 0.11), (13.68, 0.02)],
        10,
        0.0,
    );
    let f = Face::new(Vec3::new(POLE.x + 0.06, 0.0, POLE.y), Vec3::Z);
    let (top, wide, tall) = (13.2, 2.7, 1.5);
    let stripe = tall / 13.0;
    for i in 0..13 {
        let v = top - i as f32 * stripe;
        slab(
            s,
            if i % 2 == 0 { C(0xb3242f) } else { C(0xf2f1ec) },
            f,
            [if i < 7 { wide * 0.4 } else { 0.0 }, wide],
            [v - stripe, v],
            [-0.01, 0.01],
        );
    }
    let low = top - 7.0 * stripe;
    slab(s, C(0x29345f), f, [0.0, wide * 0.4], [low, top], [-0.01, 0.01]);
    for row in 0..5 {
        for column in 0..6 {
            let (u, v) = (0.1 + column as f32 * 0.175, low + 0.09 + row as f32 * 0.155);
            slab(
                s,
                C(0xf2f1ec),
                f,
                [u - 0.03, u + 0.03],
                [v - 0.03, v + 0.03],
                [-0.015, 0.015],
            );
        }
    }
    slab(s, C(0x1d1e21), f, [0.0, 1.8], [10.2, 11.4], [-0.01, 0.01]);
    slab(s, C(0xe6e6e2), f, [0.65, 1.15], [10.5, 11.1], [-0.015, 0.015]);
}

pub fn ground(s: &mut Scene, tile: glam::IVec2) {
    s.lay(tile, Mat::Lawn, &rect([222.9, -83.8, 249.3, -56.9]), 1);
    s.lay(tile, Mat::Lawn, &rect([261.6, -76.8, 271.8, -56.9]), 1);
    s.lay(tile, Mat::Mulch, &rect([236.0, -76.8, 249.6, -72.6]), 2);
    s.lay(tile, Mat::Mulch, &rect([261.4, -76.8, 271.8, -72.6]), 2);
    s.lay(tile, Mat::Mulch, &rect([268.8, -72.6, 271.8, -56.9]), 2);
    s.lay(tile, Mat::Mulch, &rect([235.6, -87.8, WEST, -76.8]), 2);
    s.lay(tile, Mat::Mulch, &rect([223.0, BEND, 236.9, -99.2]), 2);
    s.lay(tile, Mat::Mulch, &outdoors::round(vec2(227.2, -61.2), 4.9, 20), 2);
    for r in [PLAZA, YARD, LANDING] {
        s.lay(tile, Mat::Concrete, &rect(r), 3);
    }
    s.lay(tile, Mat::Asphalt, &rect(LOT), 2);
    for i in 0..12 {
        let z = -93.0 + i as f32 * 2.9;
        s.lay_path(tile, Mat::Trim, &[vec2(272.7, z), vec2(277.6, z)], 0.1, 3);
    }
}
