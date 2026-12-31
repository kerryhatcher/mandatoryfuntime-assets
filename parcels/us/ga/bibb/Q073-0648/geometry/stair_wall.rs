// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! The red wall along the last flight. Measurements from the owner's photos 7102, 7103, 7110 and 7111
//! of December 28, 2026 are in notes/washington-park.md. The cap has two rows of bricks on edge.

use super::*;

pub(super) const ENDS: [Vec2; 2] = [vec2(-780.72, 416.0), vec2(-780.72, 422.6)];
const PAIRS: usize = 74;
const CAP: f32 = 0.1;

fn top() -> f32 {
    map::ground(ENDS[1]) + 0.75
}

pub(super) fn build(m: &mut Model) {
    let [a, b] = ENDS;
    m.edge(a, b, 0.3, map::ground(a).min(map::ground(b)) - 0.8, top());
}

pub(super) fn sign_base() -> f32 {
    top() + CAP
}

pub(super) fn draw(s: &mut Scene) {
    let [a, b] = ENDS;
    let high = top();
    let bottom = map::ground(a).min(map::ground(b)) - 0.8;
    let batch = s.mat(Mat::RealRedStucco);
    batch.tint(LinearRgba::WHITE);
    // Follow the steps and the soil while sharing the photograph across the whole face.
    for side in [-1.0, 1.0] {
        let offset = Vec2::X * side * 0.15;
        let mut prev = a + offset;
        for i in 1..=PAIRS {
            let next = a.lerp(b, i as f32 / PAIRS as f32) + offset;
            render(batch, prev, next, Vec3::X * side, bottom, high);
            prev = next;
        }
        let end = if side < 0.0 { a } else { b };
        render(
            batch,
            end - offset,
            end + offset,
            Vec3::Z * side,
            bottom,
            high,
        );
    }

    let pitch = (b.y - a.y) / PAIRS as f32;
    // The mortar runs across the top and down the joints, recessed a little from the clay.
    s.real(Mat::RealLanding, [1.16, 0.91, 0.61], Vec2::Y, |batch| {
        batch.block(
            Vec3::new(a.x, high + 0.041, (a.y + b.y) * 0.5),
            Vec3::Z,
            Vec3::new(b.y - a.y - 0.008, 0.087, 0.368),
        );
    });
    for i in 0..PAIRS {
        let middle = Vec3::new(a.x, high, a.y + (i as f32 + 0.5) * pitch);
        for side in [-1.0, 1.0] {
            brick(s, middle, side, pitch);
            if i > 0 {
                joint(s, middle - Vec3::Z * pitch * 0.5, side);
            }
        }
    }
}

fn render(batch: &mut Batch, a: Vec2, b: Vec2, normal: Vec3, bottom: f32, high: f32) {
    let column = |p: Vec2| {
        let foot = map::ground(p);
        let at = |y| Vec3::new(p.x, y, p.y);
        [
            at(bottom),
            at(foot),
            at((foot + 0.32).min(high - 0.12)),
            at(high - 0.06),
            at(high),
        ]
    };
    let (left, right) = (column(a), column(b));
    for i in 0..4 {
        batch.quad([left[i], right[i], right[i + 1], left[i + 1]], normal);
    }
    batch.tint_by(|p| {
        let damp = (1.0 - (p.y - map::ground(Vec2::new(p.x, p.z))) / 0.32).clamp(0.0, 1.0);
        let soot = (1.0 - (high - p.y) / 0.06).max(0.0);
        // The same distances on both sides mirror the front when seen from the bed.
        let along = if normal.x != 0.0 {
            p.z - ENDS[0].y
        } else {
            2.0 + p.x - ENDS[0].x
        };
        let light = 1.0 - 0.34 * damp - 0.19 * soot;
        LinearRgba::new(along, high - p.y, light, 1.0)
    });
}

/// Three sections along a brick. Its outer end is chipped back at the corners and along the rim.
fn brick(s: &mut Scene, middle: Vec3, side: f32, pitch: f32) {
    let vary = |seed| rough::noise(Vec3::new(side, 0.0, middle.z * 37.0), seed);
    // 7111: about five parts brick to one part mortar across each pitch.
    let half = pitch * (5.0 / 12.0 + 0.05 * (vary(1) - 0.5));
    let height = CAP + 0.026 * (vary(2) - 0.5);
    let turn = (vary(3) - 0.5) * 0.06;
    let extent = 0.188 + 0.010 * vary(4);
    let shade = (0.61 + 0.95 * vary(5)) * if vary(6) < 0.24 { 0.38 } else { 1.0 };
    let clay = [shade, shade * (0.65 + 0.38 * vary(7)), shade * 0.67];
    let section = |x: f32, inset: f32| {
        let w = half - inset;
        let h = height - inset;
        let chip = (0.004 + vary(8).powi(2) * 0.026 + inset).min(w * 1.25);
        let other = (0.003 + 0.011 * vary(10)).min(w * 0.6);
        let base = -0.003;
        [
            (-w, base + chip),
            (-w, h - chip),
            (-w + chip, h),
            (w - other, h),
            (w, h - other),
            (w, base + 0.005),
            (w - 0.005, base),
            (-w + chip, base),
        ]
        .map(|(z, y)| middle + Vec3::new(side * x, y, z + (x - 0.1) * turn))
    };
    let inner = section(0.008, 0.0);
    let shoulder = section(extent - 0.008 - vary(11) * 0.011, 0.0);
    let end = section(extent, 0.0005 + 0.002 * vary(9));
    s.real(Mat::RealCapBrick, clay, Vec2::X, |batch| {
        for i in 0..8 {
            let j = (i + 1) % 8;
            for (a, b) in [(&inner, &shoulder), (&shoulder, &end)] {
                let normal = (a[j] - a[i]).cross(b[i] - a[i]).normalize() * side;
                batch.quad([a[i], a[j], b[j], b[i]], normal);
            }
        }
        // The top catches the sun. Almost black deposits cover some of the broken ends.
        batch.tint_by(|p| {
            let edge = (((p.x - middle.x).abs() - 0.16) / (extent - 0.16)).clamp(0.0, 1.0);
            let t = 1.0 - edge * (0.52 + 0.43 * vary(12));
            LinearRgba::new(clay[0] * t, clay[1] * t, clay[2] * t, 0.0)
        });
        for i in 1..7 {
            batch.triangle([end[0], end[i], end[i + 1]], Vec3::X * side);
        }
        let soot = 0.09 + 0.32 * vary(12);
        batch.tint(LinearRgba::new(
            clay[0] * soot,
            clay[1] * soot,
            clay[2] * soot,
            0.0,
        ));
        for i in 1..7 {
            batch.triangle([inner[0], inner[i], inner[i + 1]], Vec3::NEG_X * side);
        }
    });
}

/// Smears across the arrises and occasional tails down the exposed ends, as in 7110.
fn joint(s: &mut Scene, at: Vec3, side: f32) {
    let vary = |seed| rough::noise(Vec3::new(side, 0.0, at.z * 39.0), seed);
    let width = 0.004 + 0.006 * vary(20);
    let tail = 0.076 - 0.102 * vary(21).powi(2);
    let lip = at + Vec3::X * side * 0.194;
    let spread = |p: Vec3, w: f32| [p - Vec3::Z * w, p + Vec3::Z * w];
    let [a, b] = spread(lip + Vec3::Y * (0.095 + vary(22) * 0.009), width);
    let [c, d] = spread(
        at + Vec3::new(side * 0.11, 0.097, 0.006 * vary(23)),
        width * 0.55,
    );
    let bend = lip + Vec3::new(side * 0.002, (0.09 + tail) * 0.5, width * 0.4);
    let [e, f] = spread(bend, width * 0.6);
    let tip = lip
        + Vec3::new(
            if tail < 0.0 {
                -0.043 * side
            } else {
                -0.009 * side
            },
            tail,
            -width * 0.3,
        );
    let shade = 0.46 + 0.55 * vary(24);
    s.real(
        Mat::RealLanding,
        [1.16 * shade, 0.91 * shade, 0.61 * shade],
        Vec2::X,
        |batch| {
            batch.quad([a, b, d, c], Vec3::Y);
            batch.quad([a, b, f, e], Vec3::X * side);
            batch.triangle([e, f, tip], Vec3::X * side);
        },
    );
}
