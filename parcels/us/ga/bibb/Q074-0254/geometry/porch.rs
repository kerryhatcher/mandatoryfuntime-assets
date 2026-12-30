//! The porch of black iron round the corner, the open wooden porch at the back, and what of them a player feels.

use super::*;

/// The posts along the front (`u`) and along the left side (`v`). The steps come up between the fourth and the fifth.
const FRONT: [f32; 6] = [-6.25, -3.75, -1.95, -0.35, 1.55, 3.3];
const SIDE: [f32; 4] = [0.2, 2.5, 4.7, 6.8];
const EDGE: f32 = 0.2;
const LEFT: f32 = -6.25;
const TOP: f32 = 38.55;
const RAIL: f32 = 0.85;
/// The open porch at the back.
pub const BACK: [f32; 4] = [1.0, 18.6, 9.3, 21.4];
const BACK_POSTS: [f32; 4] = [2.9, 5.0, 7.1, 9.15];

/// A low wall beside the steps to the side door.
const CHEEK: [f32; 4] = [8.62, 3.85, 8.74, 4.9];

/// A thin rod between two places on a face, seen from every side.
fn rod(s: &mut Scene, f: Face, a: [f32; 2], b: [f32; 2], wide: f32) {
    let (a, b) = (f.p(a[0], a[1], 0.0), f.p(b[0], b[1], 0.0));
    let way = (b - a).normalize();
    ink(s, IRON, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            way,
            f.out.cross(way),
            Vec3::new(a.distance(b), wide, 0.02),
        )
    });
}

/// A flat post of openwork.
fn post(s: &mut Scene, f: Face, u: f32) {
    for way in [-0.11, 0.11] {
        slab(
            s,
            IRON,
            f,
            [u + way - 0.014, u + way + 0.014],
            [FLOOR, TOP],
            [-0.014, 0.014],
        );
    }
    let count = 6;
    let step = (TOP - FLOOR - 0.1) / count as f32;
    for i in 0..count {
        let y = FLOOR + 0.05 + i as f32 * step;
        let points = [
            [0.0, y],
            [0.09, y + step * 0.3],
            [0.02, y + step * 0.5],
            [0.09, y + step * 0.7],
            [0.0, y + step],
        ];
        for way in [-1.0, 1.0] {
            for w in points.windows(2) {
                rod(s, f, [u + way * w[0][0], w[0][1]], [u + way * w[1][0], w[1][1]], 0.018);
            }
        }
    }
    cap(s, f, u);
}

/// A leaf that stands on the edge of the roof over a post.
fn cap(s: &mut Scene, f: Face, u: f32) {
    let f = f.moved(0.0, 0.0, 0.33);
    for (half, y) in [(0.11, [38.72, 38.79]), (0.075, [38.79, 38.88]), (0.03, [38.88, 38.97])] {
        slab(s, IRON, f, [u - half, u + half], y, [-0.02, 0.02]);
    }
}

/// The lace between two posts: an arch, with scrolls in its corners and a drop in the middle.
fn lace(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let (middle, half) = ((a + b) / 2.0, (b - a) / 2.0 - 0.12);
    let spring = 37.55;
    let point = |t: f32| {
        [
            middle - half * (t * std::f32::consts::PI).cos(),
            spring + (TOP - 0.18 - spring) * (t * std::f32::consts::PI).sin().max(0.0).powf(0.7),
        ]
    };
    let count = 14;
    for i in 0..count {
        let (p, q) = (point(i as f32 / count as f32), point((i + 1) as f32 / count as f32));
        rod(s, f, p, q, 0.03);
        // Small loops hang from the arch.
        let hub = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0 - 0.04];
        rod(s, f, p, [hub[0], hub[1] - 0.035], 0.012);
        rod(s, f, [hub[0], hub[1] - 0.035], q, 0.012);
    }
    for way in [-1.0, 1.0] {
        for (x, y, r) in [(0.14, 0.13, 0.085), (0.33, 0.1, 0.06), (0.11, 0.35, 0.06)] {
            let (u, v) = (middle + way * (half - x + 0.08), TOP - y);
            for k in 0..8 {
                let turn = |k: usize| std::f32::consts::TAU * k as f32 / 8.0;
                rod(
                    s,
                    f,
                    [u + r * turn(k).cos(), v + r * turn(k).sin()],
                    [u + r * turn(k + 1).cos(), v + r * turn(k + 1).sin()],
                    0.018,
                );
            }
        }
    }
    slab(
        s,
        IRON,
        f,
        [middle - 0.035, middle + 0.035],
        [TOP - 0.3, TOP - 0.1],
        [-0.012, 0.012],
    );
}

fn rail(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    for y in [0.08, RAIL - 0.17, RAIL] {
        slab(s, IRON, f, [a, b], [FLOOR + y - 0.025, FLOOR + y], [-0.015, 0.015]);
    }
    let count = ((b - a) / 0.13).round() as usize;
    for i in 1..count {
        let u = a + (b - a) * i as f32 / count as f32;
        slab(
            s,
            IRON,
            f,
            [u - 0.008, u + 0.008],
            [FLOOR + 0.08, FLOOR + RAIL - 0.02],
            [-0.008, 0.008],
        );
    }
}

pub fn draw(s: &mut Scene) {
    let (front, side) = (facing(EDGE), left(LEFT));
    for (i, u) in FRONT.into_iter().enumerate() {
        post(s, front, u);
        if i > 0 {
            lace(s, front, [FRONT[i - 1], u]);
            if i != 4 {
                rail(s, front, [FRONT[i - 1] + 0.12, u - 0.12]);
            }
        }
    }
    for (i, v) in SIDE.into_iter().enumerate() {
        if i > 0 {
            post(s, side, -v);
            lace(s, side, [-v, -SIDE[i - 1]]);
            rail(s, side, [-v + 0.12, -SIDE[i - 1] - 0.12]);
        } else {
            post(s, side, -v - 0.13);
        }
    }
    canopy(s);
    // The blocks beside the steps have round ends.
    for u in [-0.32, 1.52] {
        cuboid(s, STONE, [u - 0.16, u + 0.16], [FOOT, 35.35], [-1.0, 0.03]);
        let c = at(u, -1.0);
        drum(s, STONE, [c.x, c.y], (FOOT, 0.158), (35.33, 0.158), 12, 0.0);
    }
    side_rail(s);
    back_porch(s);
}

/// The metal roof: two slopes that meet at the corner.
fn canopy(s: &mut Scene) {
    let tin = C(0x33383b);
    let (low, high) = (38.72, 39.44);
    let (u, v) = (LEFT - 0.35, EDGE - 0.35);
    let [corner, inner] = [p3(u, low, v), p3(-4.2, high, 2.1)];
    let (end, end_high) = (p3(3.42, low, v), p3(3.42, high, 2.1));
    let (back, back_high) = (p3(u, low, 7.0), p3(-4.2, high, 7.0));
    let above = Vec3::Y * 900.0;
    for slope in [[corner, end, end_high, inner], [back, corner, inner, back_high]] {
        sheet3(s, tin, &slope, slope[0] + above);
        sheet3(s, C(0x4a5054), &slope.map(|p| p - Vec3::Y * 0.05), slope[0] - above);
    }
    // Seams, and the gutter.
    let seam = |s: &mut Scene, a: Vec3, b: Vec3| {
        let way = (b - a).normalize();
        let side = way.cross(Vec3::Y).normalize();
        ink(s, C(0x24282b), |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                side.cross(way),
                Vec3::new(a.distance(b), 0.05, 0.03),
            )
        });
    };
    seam(s, corner, inner);
    for i in 1..14 {
        let x = u + i as f32 * 0.7;
        let part = ((x - u) / 2.4).min(1.0);
        seam(s, p3(x, low, v), p3(x, low + (high - low) * part, v + 2.25 * part));
    }
    for i in 1..10 {
        let z = v + i as f32 * 0.7;
        let part = ((z - v) / 2.25).min(1.0);
        seam(s, p3(u, low, z), p3(u + 2.4 * part, low + (high - low) * part, z));
    }
    cuboid(s, IRON, [u, 3.4], [TOP, low], [v, v + 0.4]);
    cuboid(s, IRON, [u, u + 0.4], [TOP, low], [v + 0.4, 6.98]);
}

/// The rail of the small landing at the side door.
fn side_rail(s: &mut Scene) {
    let [u0, v0, u1, v1] = CHEEK;
    cuboid(s, STONE, [u0, u1], [FOOT, FLOOR + 0.02], [v0, v1]);
    rail(s, right(8.66), [3.95, 6.36]);
    rail(s, behind(6.36), [-8.64, -7.42]);
}

fn back_porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = BACK;
    let wood = C(0x9c948a);
    cuboid(s, wood, [u0, u1], [35.3, 35.5], [v0 + 0.01, v1]);
    cuboid(s, WHITE, [u0, u1], [38.85, 39.1], [v1 - 0.32, v1 - 0.08]);
    for u in BACK_POSTS {
        cuboid(s, WHITE, [u - 0.09, u + 0.09], [35.5, 38.85], [21.11, 21.29]);
        cuboid(s, BRICK, [u - 0.15, u + 0.15], [FOOT, 35.3], [21.05, 21.35]);
    }
    let (rails, end) = (behind(21.2), right(9.2));
    for (f, line) in [(rails, [-u1 + 0.24, -2.99]), (end, [v0 + 0.02, 21.1])] {
        for y in [35.62, 36.4] {
            slab(s, WHITE, f, line, [y - 0.07, y], [-0.03, 0.03]);
        }
        let count = ((line[1] - line[0]) / 0.18) as usize;
        for i in 0..count {
            let u = line[0] + (i as f32 + 0.5) * (line[1] - line[0]) / count as f32;
            slab(s, WHITE, f, [u - 0.02, u + 0.02], [35.62, 36.33], [-0.02, 0.02]);
        }
    }
}
