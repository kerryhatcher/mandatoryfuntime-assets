//! The porches: brick round the north door, wood on the east and the west, and the low part round the south door.

use super::walls::{blind, pointed};
use super::*;

/// The brick porch of the north door.
const NORTH: [f32; 4] = [-1131.5, 1612.0, -1127.1, 1613.9];
/// The middle of its door, and half the width of the way in behind.
pub const DOOR: f32 = -1129.3;
pub const WAY: f32 = 1.12;
/// The wooden porches, each with its open side to the street.
const EAST: [f32; 4] = [-1115.1, 1622.7, -1112.6, 1625.9];
const WEST: [f32; 4] = [-1149.0, 1622.5, -1146.3, 1625.7];

fn posts() -> [Vec2; 8] {
    let [_, a, x, b] = EAST;
    let [w, c, _, d] = WEST;
    [
        [x - 0.15, a + 0.15],
        [x - 0.15, b - 0.15],
        [x - 1.5, a + 0.15],
        [x - 1.5, b - 0.15],
        [w + 0.15, c + 0.15],
        [w + 0.15, d - 0.15],
        [w + 1.5, c + 0.15],
        [w + 1.5, d - 0.15],
    ]
    .map(Vec2::from)
}

pub fn draw(s: &mut Scene) {
    north(s);
    south(s);
    let ground = |p: Vec2| map::ground(p) - 0.2;
    // East: one storey, with curved braces under a steep roof.
    let f = Face::new(Vec3::new(EAST[2], 0.0, (EAST[1] + EAST[3]) / 2.0), Vec3::X);
    for p in &posts()[..4] {
        post(s, *p, ground(*p), 41.4);
    }
    roof(s, f, 1.6, EAST[2] - EAST[0], [41.5, 44.6]);
    let wall = side(SOUTH_EAST, Vec3::X).moved(0.0, map::ground(Vec2::new(-1114.0, 1624.3)), 0.0);
    let wall = Face::new(Vec3::new(wall.at.x, wall.at.y, (EAST[1] + EAST[3]) / 2.0), Vec3::X);
    door(s, wall.moved(0.0, CELLAR - wall.at.y, 0.0), 0.5, 2.3);

    // West: a balcony on posts, under the same kind of roof.
    let f = Face::new(Vec3::new(WEST[0], 0.0, (WEST[1] + WEST[3]) / 2.0), Vec3::NEG_X);
    for p in &posts()[4..] {
        post(s, *p, ground(*p), 39.2);
        post(s, *p, 39.6, 42.1);
    }
    cube(s, WHITE, [WEST[0], WEST[2]], [39.15, 39.62], [WEST[1], WEST[3]]);
    let long = WEST[2] - WEST[0];
    rail(s, f.moved(0.0, 39.62, -0.12), [-1.45, 1.45]);
    for (z, out) in [(WEST[1] + 0.12, Vec3::NEG_Z), (WEST[3] - 0.12, Vec3::Z)] {
        rail(
            s,
            Face::new(Vec3::new((WEST[0] + WEST[2]) / 2.0, 39.62, z), out),
            [-long / 2.0 + 0.2, long / 2.0],
        );
    }
    roof(s, f, 1.6, long, [42.1, 45.1]);
    let wall = Face::new(Vec3::new(SMALL_TOWER[0], 0.0, 1624.9), Vec3::NEG_X);
    door(s, wall.moved(0.0, CELLAR, 0.0), 0.5, 2.3);
    door(s, wall.moved(0.0, rooms::MAIN, 0.0), 0.5, 2.3);
}

/// A chamfered post with a base and a head.
fn post(s: &mut Scene, p: Vec2, foot: f32, top: f32) {
    lathe(
        s,
        WHITE,
        [p.x, p.y],
        &[
            (foot, 0.16),
            (foot + 0.7, 0.16),
            (foot + 0.75, 0.1),
            (top - 0.5, 0.1),
            (top - 0.45, 0.17),
            (top, 0.17),
        ],
        8,
        FRAC_PI_8,
    );
}

/// A balustrade of crossed bars.
fn rail(s: &mut Scene, f: Face, [u0, u1]: [f32; 2]) {
    for v in [0.08, 0.85] {
        slab(s, WHITE, f, [u0, u1], [v, v + 0.09], [-0.05, 0.05]);
    }
    let count = ((u1 - u0) / 0.45).round() as usize;
    let step = (u1 - u0) / count as f32;
    for i in 0..count {
        let u = u0 + i as f32 * step;
        ring(s, WHITE, f, [u + step / 2.0, 0.5], 0.13, 0.19, [-0.03, 0.03]);
        slab(s, WHITE, f, [u - 0.02, u + 0.02], [0.17, 0.85], [-0.03, 0.03]);
    }
}

/// A steep slate roof over a porch, from its open end at `f` back to the wall, with an arched board in the gable.
fn roof(s: &mut Scene, f: Face, half: f32, deep: f32, [eave, ridge]: [f32; 2]) {
    let above = f.p(0.0, 300.0, 0.0);
    for way in [-1.0, 1.0] {
        let slope = [
            f.p(way * (half + 0.3), eave - 0.35, 0.25),
            f.p(way * (half + 0.3), eave - 0.35, -deep),
            f.p(0.0, ridge, -deep),
            f.p(0.0, ridge, 0.25),
        ];
        sheet3(s, SLATE, &slope, above);
        sheet3(
            s,
            C(0xcfc8b4),
            &slope.map(|p| p - Vec3::Y * 0.06),
            f.p(0.0, -300.0, 0.0),
        );
        bar(
            s,
            WHITE,
            f,
            [way * (half + 0.35), eave - 0.45],
            [0.0, ridge + 0.05],
            0.22,
            [0.2, 0.32],
        );
        slab(
            s,
            WHITE,
            f.moved(way * (half - 0.15), 0.0, 0.0),
            [-0.08, 0.08],
            [eave - 0.1, eave + 0.1],
            [-deep, 0.0],
        );
    }
    let curve = |r: f32| arch(0.0, r, eave - 0.3, r * 1.2, 8);
    band(s, WHITE, f, &curve(half - 0.45), &curve(half - 0.28), [-0.1, 0.05]);
    slab(s, WHITE, f, [-0.05, 0.05], [eave + 1.0, ridge - 0.1], [-0.08, 0.04]);
}

/// A pointed light over a door, and the frame of both.
fn door(s: &mut Scene, f: Face, half: f32, high: f32) {
    let curve = |more: f32| pointed(0.0, half + more, 0.0, high);
    band(s, WHITE, f, &curve(0.0), &curve(0.16), [0.0, 0.1]);
    let light = curve(0.0);
    poly(s, M(Mat::Glass), f, &light[1..light.len() - 1], 0.03);
    slab(s, WHITE, f, [-half, half], [high - 0.05, high + 0.06], [0.0, 0.1]);
}

fn north(s: &mut Scene) {
    let [x0, z0, x1, z1] = NORTH;
    let (half, eave, ridge) = ((x1 - x0) / 2.0, 40.9, 45.0);
    // The way in goes through the middle of it.
    let lintel = grounds::SILL + 2.42;
    cube(s, BRICK, [x0, DOOR - WAY], [35.0, eave], [z0, z1]);
    cube(s, BRICK, [DOOR + WAY, x1], [35.0, eave], [z0, z1]);
    cube(s, BRICK, [DOOR - WAY, DOOR + WAY], [lintel, eave], [z0, z1]);
    let f = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
    prism(
        s,
        BRICK,
        f,
        &[[-half, eave - 0.01], [half, eave - 0.01], [0.0, ridge]],
        [-(z1 - z0), 0.0],
    );
    slab(s, WHITE, f, [-half - 0.1, -1.3], [BELT - 0.5, BELT], [-1.5, 0.1]);
    slab(s, WHITE, f, [1.3, half + 0.1], [BELT - 0.5, BELT], [-1.5, 0.1]);
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [way * (half + 0.12), eave + 0.05],
            [0.0, ridge + 0.15],
            0.34,
            [-(z1 - z0), 0.22],
        );
        slab(
            s,
            WHITE,
            f,
            [way * half - 0.3, way * half + 0.3],
            [eave - 0.35, eave + 0.45],
            [-1.6, 0.26],
        );
    }
    finial(s, f.p(0.0, ridge + 0.2, 0.0));
    // The arch over the door, with a wheel and two smaller lights in it.
    let f = f.moved(0.0, grounds::SILL, 0.0);
    let curve = |r: f32| pointed(0.0, r, 0.0, 2.55);
    band(s, C(0xc8bda6), f, &curve(1.12), &curve(1.42), [0.0, 0.16]);
    band(s, DARK_BRICK, f, &curve(1.42), &curve(1.62), [0.0, 0.08]);
    let light = curve(1.12);
    poly(s, C(0xf3e8c4), f, &light[1..light.len() - 1], 0.03);
    for (u, v, r) in [(0.0, 3.35, 0.42), (-0.6, 2.88, 0.3), (0.6, 2.88, 0.3)] {
        ring(s, WHITE, f, [u, v], r - 0.07, r + 0.02, [0.03, 0.1]);
        ring(s, WHITE, f, [u, v], 0.07, 0.12, [0.03, 0.08]);
    }
    slab(s, WHITE, f, [-1.12, 1.12], [2.42, 2.57], [0.0, 0.12]);
    for way in [-1.0, 1.0] {
        let p = f.p(way * 1.52, 0.0, 0.1);
        lathe(
            s,
            C(0xc8bda6),
            [p.x, p.z],
            &[(p.y, 0.14), (p.y + 0.25, 0.09), (p.y + 2.4, 0.09), (p.y + 2.6, 0.15)],
            8,
            0.0,
        );
    }
    // The lamp in the gable.
    slab(s, M(Mat::Metal), f, [-0.05, 0.05], [5.05, 5.15], [0.0, 0.45]);
    slab(s, M(Mat::Metal), f, [-0.16, 0.16], [4.6, 5.05], [0.3, 0.6]);
    slab(s, M(Mat::SignGlow), f, [-0.12, 0.12], [4.66, 5.0], [0.28, 0.62]);
}

fn finial(s: &mut Scene, at: Vec3) {
    super::roofs::finial(s, at, 1.5);
}

/// The low part at the foot of the turret, whose doors stay shut and whose white belt comes down in a slope over the door.
fn south(s: &mut Scene) {
    let f = side(SOUTH_LOW, Vec3::Z);
    let half = (SOUTH_LOW[2] - SOUTH_LOW[0]) / 2.0;
    slab(s, WHITE, f, [-half - 0.15, half + 0.15], [39.3, 39.62], [0.0, 0.18]);
    for out in [Vec3::NEG_X, Vec3::X] {
        slab(
            s,
            WHITE,
            side(SOUTH_LOW, out),
            [
                -(SOUTH_LOW[3] - SOUTH_LOW[1]) / 2.0,
                (SOUTH_LOW[3] - SOUTH_LOW[1]) / 2.0,
            ],
            [39.3, 39.62],
            [0.0, 0.15],
        );
    }
    for u in [-2.6, -1.0] {
        blind(s, f, u * f.right.x, 0.42, [36.9, 38.6]);
    }
    let x = f.at.x + half - 1.5;
    let low = map::ground(Vec2::new(x, SOUTH_LOW[3] + 0.6));
    let f = f.moved((half - 1.5) * f.right.x, low, 0.0);
    slab(s, WHITE, f, [-1.05, 1.05], [-0.3, 2.55], [0.0, 0.08]);
    let head = arch(0.0, 1.05, 2.54, 0.35, 6);
    prism(s, WHITE, f, &head, [0.0, 0.08]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            C(0xe3dfd0),
            f,
            [way * 0.44 - 0.42, way * 0.44 + 0.42],
            [0.02, 2.4],
            [0.08, 0.12],
        );
        panel(
            s,
            M(Mat::LitWindow),
            f,
            [way * 0.44 - 0.14, way * 0.44 + 0.14],
            [1.1, 2.1],
            0.13,
        );
        slab(
            s,
            M(Mat::Steel),
            f,
            [way * 0.1 - 0.02, way * 0.1 + 0.02],
            [0.95, 1.2],
            [0.12, 0.17],
        );
    }
}
