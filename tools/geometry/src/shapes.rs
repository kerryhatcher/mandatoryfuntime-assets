// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
#![allow(dead_code)]
use crate::{batch::triangulate, *};
use std::f32::consts::{PI, TAU};
/// A material, or any colour.
#[derive(Clone, Copy)]
pub enum Ink {
    M(Mat),
    C(u32),
}

use Ink::{C, M};

/// Draws triangles in one ink.
pub fn ink(s: &mut Scene, paint: Ink, draw: impl FnOnce(&mut Batch)) {
    match paint {
        M(mat) => draw(s.mat(mat)),
        C(rgb) => s.tinted(rgb, draw),
    }
}

pub fn quad(s: &mut Scene, paint: Ink, corners: [Vec3; 4], normal: Vec3) {
    ink(s, paint, |b| b.quad(corners, normal));
}

pub fn tri(s: &mut Scene, paint: Ink, corners: [Vec3; 3], normal: Vec3) {
    ink(s, paint, |b| b.triangle(corners, normal));
}

/// A face of the roof or a vault from its corners, turned to the side that `toward` is on.
pub fn sheet3(s: &mut Scene, paint: Ink, corners: &[Vec3], toward: Vec3) {
    for i in 2..corners.len() {
        let [a, b, c] = [corners[0], corners[i - 1], corners[i]];
        let mut normal = (b - a).cross(c - a).normalize_or_zero();
        if normal == Vec3::ZERO {
            continue;
        }
        if normal.dot(toward - (a + b + c) / 3.0) < 0.0 {
            normal = -normal;
        }
        tri(s, paint, [a, b, c], normal);
    }
}

/// A box between two corners, square to the map.
pub fn cube(s: &mut Scene, paint: Ink, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2]) {
    let at = Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    ink(s, paint, |b| {
        b.block(
            at,
            Vec3::X,
            Vec3::new((x1 - x0).abs(), (y1 - y0).abs(), (z1 - z0).abs()),
        )
    });
}

/// A box of `size` centred on `at`, its first side along the level direction `along`.
pub fn block(s: &mut Scene, paint: Ink, at: Vec3, along: Vec3, size: Vec3) {
    ink(s, paint, |b| b.block(at, along, size));
}

/// A flat surface seen from one side: `u` runs to its right, `v` up from its foot, and `d` out of it.
#[derive(Clone, Copy)]
pub struct Face {
    pub at: Vec3,
    pub right: Vec3,
    pub out: Vec3,
}

impl Face {
    /// Facing the level direction `out`, with its origin at `at`.
    pub fn new(at: Vec3, out: Vec3) -> Face {
        let out = out.with_y(0.0).normalize();
        Face {
            at,
            right: Vec3::Y.cross(out),
            out,
        }
    }

    pub fn p(&self, u: f32, v: f32, d: f32) -> Vec3 {
        self.at + self.right * u + Vec3::Y * v + self.out * d
    }

    pub fn moved(&self, u: f32, v: f32, d: f32) -> Face {
        Face {
            at: self.p(u, v, d),
            ..*self
        }
    }
}

pub fn panel(s: &mut Scene, paint: Ink, f: Face, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], d: f32) {
    quad(
        s,
        paint,
        [
            f.p(u0, v0, d),
            f.p(u1, v0, d),
            f.p(u1, v1, d),
            f.p(u0, v1, d),
        ],
        f.out,
    );
}

pub fn slab(
    s: &mut Scene,
    paint: Ink,
    f: Face,
    [u0, u1]: [f32; 2],
    [v0, v1]: [f32; 2],
    [d0, d1]: [f32; 2],
) {
    let at = f.p((u0 + u1) / 2.0, (v0 + v1) / 2.0, (d0 + d1) / 2.0);
    block(s, paint, at, f.right, Vec3::new(u1 - u0, v1 - v0, d1 - d0));
}

/// A flat shape on a face.
pub fn poly(s: &mut Scene, paint: Ink, f: Face, points: &[[f32; 2]], d: f32) {
    let mut points = points.to_vec();
    let area: f32 = (0..points.len())
        .map(|i| Vec2::from(points[i]).perp_dot(Vec2::from(points[(i + 1) % points.len()])))
        .sum();
    if area < 0.0 {
        points.reverse();
    }
    for t in triangulate(&points) {
        tri(
            s,
            paint,
            t.map(|i| f.p(points[i][0], points[i][1], d)),
            f.out,
        );
    }
}

/// A shape with thickness: its front at `d1`, and its sides back to `d0`.
pub fn prism(s: &mut Scene, paint: Ink, f: Face, points: &[[f32; 2]], [d0, d1]: [f32; 2]) {
    poly(s, paint, f, points, d1);
    let middle = points.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / points.len() as f32;
    for i in 0..points.len() {
        let (a, b) = (
            Vec2::from(points[i]),
            Vec2::from(points[(i + 1) % points.len()]),
        );
        let mut n = (b - a).perp().normalize_or_zero();
        if n.dot((a + b) / 2.0 - middle) < 0.0 {
            n = -n;
        }
        quad(
            s,
            paint,
            [
                f.p(a.x, a.y, d0),
                f.p(b.x, b.y, d0),
                f.p(b.x, b.y, d1),
                f.p(a.x, a.y, d1),
            ],
            f.right * n.x + Vec3::Y * n.y,
        );
    }
}

/// The curve of an arch from its left foot to its right: `half` its width, rising `rise` above `spring`. A rise
/// more than `half` makes a pointed arch, and one equal to it a round one.
pub fn arch(u: f32, half: f32, spring: f32, rise: f32, steps: usize) -> Vec<[f32; 2]> {
    // Two arcs cannot make an arch lower than it is half wide: draw a low one with a slight point.
    if rise < half {
        let right = |i: usize| {
            let a = i as f32 / steps as f32;
            let turn = a * PI / 2.0;
            [
                half * turn.cos(),
                spring + rise * (0.75 * turn.sin() + 0.25 * a),
            ]
        };
        let left = (0..=steps).map(right).map(|[x, y]| [u - x, y]);
        return left
            .chain((0..steps).rev().map(right).map(|[x, y]| [u + x, y]))
            .collect();
    }
    let centre = (rise * rise - half * half) / (2.0 * half);
    let radius = half + centre;
    let top = (rise / radius).clamp(-1.0, 1.0).asin();
    let top = if centre < 0.0 { PI - top } else { top };
    let right: Vec<[f32; 2]> = (0..=steps)
        .map(|i| {
            let a = top * i as f32 / steps as f32;
            [-centre + radius * a.cos(), spring + radius * a.sin()]
        })
        .collect();
    let left = right.iter().map(|&[x, y]| [u - x, y]);
    left.chain(right.iter().rev().skip(1).map(|&[x, y]| [u + x, y]))
        .collect()
}

/// The curve of part of a circle, from `from` to `to` radians.
pub fn circle(u: f32, v: f32, r: f32, from: f32, to: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            [u + r * a.cos(), v + r * a.sin()]
        })
        .collect()
}

/// A moulding between two curves with as many points, standing from `d0` to `d1`.
pub fn band(
    s: &mut Scene,
    paint: Ink,
    f: Face,
    inner: &[[f32; 2]],
    outer: &[[f32; 2]],
    [d0, d1]: [f32; 2],
) {
    for i in 1..inner.len().min(outer.len()) {
        let [a, b, c, d] = [inner[i - 1], inner[i], outer[i], outer[i - 1]];
        quad(s, paint, [a, b, c, d].map(|[u, v]| f.p(u, v, d1)), f.out);
        for ([p, q], away) in [([a, b], d), ([d, c], a)] {
            let edge = Vec2::from(q) - Vec2::from(p);
            let mut n = edge.perp().normalize_or_zero();
            if n.dot(Vec2::from(p) - Vec2::from(away)) < 0.0 {
                n = -n;
            }
            quad(
                s,
                paint,
                [
                    f.p(p[0], p[1], d0),
                    f.p(q[0], q[1], d0),
                    f.p(q[0], q[1], d1),
                    f.p(p[0], p[1], d1),
                ],
                f.right * n.x + Vec3::Y * n.y,
            );
        }
    }
}

pub fn ring(s: &mut Scene, paint: Ink, f: Face, [u, v]: [f32; 2], r0: f32, r1: f32, d: [f32; 2]) {
    let steps = (8.0 + r1 * 12.0) as usize;
    band(
        s,
        paint,
        f,
        &circle(u, v, r0, 0.0, TAU, steps),
        &circle(u, v, r1, 0.0, TAU, steps),
        d,
    );
}

pub fn disc(s: &mut Scene, paint: Ink, f: Face, [u, v]: [f32; 2], r: f32, d: f32) {
    let steps = (8.0 + r * 10.0) as usize;
    let rim = circle(u, v, r, 0.0, TAU, steps);
    for pair in rim.windows(2) {
        tri(
            s,
            paint,
            [
                f.p(u, v, d),
                f.p(pair[0][0], pair[0][1], d),
                f.p(pair[1][0], pair[1][1], d),
            ],
            f.out,
        );
    }
}

/// A straight bar on a face, from one point to another.
pub fn bar(s: &mut Scene, paint: Ink, f: Face, a: [f32; 2], b: [f32; 2], width: f32, d: [f32; 2]) {
    let side = (Vec2::from(b) - Vec2::from(a)).normalize_or_zero().perp() * width / 2.0;
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    prism(
        s,
        paint,
        f,
        &[
            (a - side).into(),
            (b - side).into(),
            (b + side).into(),
            (a + side).into(),
        ],
        d,
    );
}

/// A many-sided drum, cone or bulb: `r0` at the foot and `r1` at the head, which is closed. `turn` is where the
/// first corner is, in radians.
pub fn drum(
    s: &mut Scene,
    paint: Ink,
    [x, z]: [f32; 2],
    (y0, r0): (f32, f32),
    (y1, r1): (f32, f32),
    sides: usize,
    turn: f32,
) {
    let corner = |i: usize, r: f32, y: f32| {
        let a = turn + i as f32 / sides as f32 * TAU;
        Vec3::new(x + r * a.cos(), y, z + r * a.sin())
    };
    for i in 0..sides {
        let [a, b, c, d] = [
            corner(i, r0, y0),
            corner(i + 1, r0, y0),
            corner(i + 1, r1, y1),
            corner(i, r1, y1),
        ];
        let mid = turn + (i as f32 + 0.5) / sides as f32 * TAU;
        let normal = (Vec3::new(mid.cos(), 0.0, mid.sin()) * (y1 - y0) + Vec3::Y * (r0 - r1))
            .normalize_or_zero();
        quad(s, paint, [a, b, c, d], normal);
        if r1 > 0.02 {
            tri(s, paint, [Vec3::new(x, y1, z), d, c], Vec3::Y);
        }
    }
}

/// A stack of drums: each point is a height and a radius.
pub fn lathe(
    s: &mut Scene,
    paint: Ink,
    at: [f32; 2],
    profile: &[(f32, f32)],
    sides: usize,
    turn: f32,
) {
    for pair in profile.windows(2) {
        drum(s, paint, at, pair[0], pair[1], sides, turn);
    }
}
