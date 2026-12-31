//! Shapes for Gothic work: walls seen face on, pointed arches, rings, colonnettes and many-sided turrets.
//! The other buildings of the block use them too.

use std::f32::consts::{PI, TAU};

use crate::{
    batch::{Batch, triangulate},
    city::*,
};

/// A material, or any colour.
#[derive(Clone, Copy)]
pub enum Ink {
    M(Mat),
    C(u32),
}

use Ink::{C, M};

pub const BRICK: Ink = M(Mat::OrangeBrick);
pub const SHADE: Ink = M(Mat::Maroon);
pub const MARBLE: Ink = M(Mat::Trim);
pub const VEINED: Ink = C(0xa9adb5);
pub const VERDIGRIS: Ink = C(0x99bab3);
pub const SEAM: Ink = C(0x86a8a1);
pub const SLATE: Ink = C(0x73737a);
pub const DIAMOND: Ink = C(0x9e4c4c);
pub const CREAM_CAP: Ink = C(0xd1c78c);
pub const PANE: Ink = C(0x333d52);
pub const LEAD: Ink = C(0x8a909c);
pub const IRON: Ink = M(Mat::Metal);
pub const RUBBLE: Ink = M(Mat::Stone);
pub const WOOD: Ink = M(Mat::Pine);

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
    slab(
        s,
        paint,
        f,
        [u0.min(u1), u0.max(u1)],
        [v0.min(v1), v0.max(v1)],
        [d - 0.006, d],
    );
}

pub fn slab(s: &mut Scene, paint: Ink, f: Face, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], [d0, d1]: [f32; 2]) {
    let (u0, u1) = (u0.min(u1), u0.max(u1));
    let (v0, v1) = (v0.min(v1), v0.max(v1));
    let (d0, d1) = (d0.min(d1), d0.max(d1));
    if u1 - u0 <= 1e-5 || v1 - v0 <= 1e-5 || d1 - d0 <= 1e-5 {
        return;
    }
    let at = f.p((u0 + u1) / 2.0, (v0 + v1) / 2.0, (d0 + d1) / 2.0);
    block(s, paint, at, f.right, Vec3::new(u1 - u0, v1 - v0, d1 - d0));
}

/// A thin closed shape on a face, with its front at `d`.
pub fn poly(s: &mut Scene, paint: Ink, f: Face, points: &[[f32; 2]], d: f32) {
    prism(s, paint, f, points, [d - 0.006, d]);
}

/// Removes duplicate and collinear vertices from a 2D polygon ring and ensures positive signed area.
fn clean_poly(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut ring: Vec<[f32; 2]> = Vec::with_capacity(points.len());
    for &p in points {
        if ring
            .last()
            .is_none_or(|&q| Vec2::from(p).distance(Vec2::from(q)) > 1e-5)
        {
            ring.push(p);
        }
    }
    while ring.len() > 1 && Vec2::from(ring[0]).distance(Vec2::from(*ring.last().unwrap())) <= 1e-5 {
        ring.pop();
    }
    let mut changed = true;
    while changed && ring.len() >= 3 {
        changed = false;
        let mut next = Vec::with_capacity(ring.len());
        let n = ring.len();
        for i in 0..n {
            let a = Vec2::from(ring[(i + n - 1) % n]);
            let b = Vec2::from(ring[i]);
            let c = Vec2::from(ring[(i + 1) % n]);
            let ab = b - a;
            let bc = c - b;
            let scale = ab.length() * bc.length();
            if scale > 0.0 && ab.perp_dot(bc).abs() > 1e-5 * scale {
                next.push(ring[i]);
            } else {
                changed = true;
            }
        }
        ring = next;
    }
    if ring.len() < 3 {
        return Vec::new();
    }
    let area: f32 = (0..ring.len())
        .map(|i| Vec2::from(ring[i]).perp_dot(Vec2::from(ring[(i + 1) % ring.len()])))
        .sum();
    if area.abs() <= 1e-7 {
        return Vec::new();
    }
    if area < 0.0 {
        ring.reverse();
    }
    ring
}

/// A closed extruded shape: front at `d1`, back at `d0`, and outward sides connecting them.
pub fn prism(s: &mut Scene, paint: Ink, f: Face, points: &[[f32; 2]], [d0, d1]: [f32; 2]) {
    let (d0, d1) = (d0.min(d1), d0.max(d1));
    if d1 - d0 <= 1e-5 {
        return;
    }
    let ring = clean_poly(points);
    if ring.len() < 3 {
        return;
    }
    let tris = triangulate(&ring);
    if tris.is_empty() {
        return;
    }
    for t in &tris {
        tri(s, paint, t.map(|i| f.p(ring[i][0], ring[i][1], d1)), f.out);
        tri(s, paint, t.map(|i| f.p(ring[i][0], ring[i][1], d0)), -f.out);
    }
    for i in 0..ring.len() {
        let (a, b) = (Vec2::from(ring[i]), Vec2::from(ring[(i + 1) % ring.len()]));
        let edge = b - a;
        let n = Vec2::new(edge.y, -edge.x).normalize_or_zero();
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
            [half * turn.cos(), spring + rise * (0.75 * turn.sin() + 0.25 * a)]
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

/// A closed moulding between two curves with as many points, standing from `d0` to `d1`.
pub fn band(s: &mut Scene, paint: Ink, f: Face, inner: &[[f32; 2]], outer: &[[f32; 2]], [d0, d1]: [f32; 2]) {
    let (d0, d1) = (d0.min(d1), d0.max(d1));
    let n = inner.len().min(outer.len());
    if n < 2 || d1 - d0 <= 1e-5 {
        return;
    }
    let mut segs: Vec<([f32; 2], [f32; 2])> = Vec::with_capacity(n);
    for i in 0..n {
        if let Some(&(pi, po)) = segs.last() {
            if Vec2::from(inner[i]).distance(Vec2::from(pi)) <= 1e-5
                && Vec2::from(outer[i]).distance(Vec2::from(po)) <= 1e-5
            {
                continue;
            }
        }
        segs.push((inner[i], outer[i]));
    }
    if segs.len() < 2 {
        return;
    }
    for i in 1..segs.len() {
        let [(a, d), (b, c)] = [segs[i - 1], segs[i]];
        quad(s, paint, [a, b, c, d].map(|[u, v]| f.p(u, v, d1)), f.out);
        quad(s, paint, [a, b, c, d].map(|[u, v]| f.p(u, v, d0)), -f.out);
        for ([p, q], away) in [([a, b], d), ([d, c], a)] {
            let edge = Vec2::from(q) - Vec2::from(p);
            if edge.length_squared() <= 1e-10 {
                continue;
            }
            let mut n = edge.perp().normalize();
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
    // End caps closing the strip at both ends.
    for ((a, d), (next_a, next_d)) in [(segs[0], segs[1]), (segs[segs.len() - 1], segs[segs.len() - 2])] {
        let edge = Vec2::from(d) - Vec2::from(a);
        if edge.length_squared() <= 1e-10 {
            continue;
        }
        let mut n = edge.perp().normalize();
        let mid_end = (Vec2::from(a) + Vec2::from(d)) * 0.5;
        let mid_in = (Vec2::from(next_a) + Vec2::from(next_d)) * 0.5;
        if n.dot(mid_end - mid_in) < 0.0 {
            n = -n;
        }
        quad(
            s,
            paint,
            [
                f.p(a[0], a[1], d0),
                f.p(d[0], d[1], d0),
                f.p(d[0], d[1], d1),
                f.p(a[0], a[1], d1),
            ],
            f.right * n.x + Vec3::Y * n.y,
        );
    }
}

pub fn ring(s: &mut Scene, paint: Ink, f: Face, [u, v]: [f32; 2], r0: f32, r1: f32, d: [f32; 2]) {
    // Two closed half-rings avoid a genus-1 torus shell while reading as one ring.
    let steps = ((4.0 + r1 * 6.0) as usize).max(4);
    let gap = 0.001;
    for (from, to) in [(gap, PI - gap), (PI + gap, TAU - gap)] {
        band(
            s,
            paint,
            f,
            &circle(u, v, r0, from, to, steps),
            &circle(u, v, r1, from, to, steps),
            d,
        );
    }
}

pub fn disc(s: &mut Scene, paint: Ink, f: Face, [u, v]: [f32; 2], r: f32, d: f32) {
    if r <= 1e-4 {
        return;
    }
    let steps = ((8.0 + r * 10.0) as usize).max(6);
    let d0 = d - 0.006;
    let rim: Vec<[f32; 2]> = (0..steps)
        .map(|i| {
            let a = TAU * i as f32 / steps as f32;
            [u + r * a.cos(), v + r * a.sin()]
        })
        .collect();
    for i in 0..steps {
        let j = (i + 1) % steps;
        let (p0, p1) = (rim[i], rim[j]);
        tri(
            s,
            paint,
            [f.p(u, v, d), f.p(p0[0], p0[1], d), f.p(p1[0], p1[1], d)],
            f.out,
        );
        tri(
            s,
            paint,
            [f.p(u, v, d0), f.p(p0[0], p0[1], d0), f.p(p1[0], p1[1], d0)],
            -f.out,
        );
        let mid = ((Vec2::from(p0) + Vec2::from(p1)) * 0.5 - Vec2::new(u, v)).normalize_or_zero();
        quad(
            s,
            paint,
            [
                f.p(p0[0], p0[1], d0),
                f.p(p1[0], p1[1], d0),
                f.p(p1[0], p1[1], d),
                f.p(p0[0], p0[1], d),
            ],
            f.right * mid.x + Vec3::Y * mid.y,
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

/// A many-sided closed drum, cone or bulb: `r0` at the foot and `r1` at the head. `turn` is where the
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
    lathe(s, paint, [x, z], &[(y0, r0), (y1, r1)], sides, turn);
}

/// A closed solid of revolution: each point is a height and a radius.
pub fn lathe(s: &mut Scene, paint: Ink, at: [f32; 2], profile: &[(f32, f32)], sides: usize, turn: f32) {
    if sides < 3 || profile.len() < 2 {
        return;
    }
    let mut clean: Vec<(f32, f32)> = Vec::with_capacity(profile.len());
    for &(y, r) in profile {
        let r = r.max(0.0);
        if clean
            .last()
            .is_none_or(|&(py, pr)| (y - py).abs() > 1e-5 || (r - pr).abs() > 1e-5)
        {
            clean.push((y, r));
        }
    }
    if clean.len() < 2 {
        return;
    }
    let [x, z] = at;
    let ring: Vec<(f32, f32)> = (0..sides)
        .map(|i| {
            let a = turn + i as f32 / sides as f32 * TAU;
            (a.cos(), a.sin())
        })
        .collect();
    let corner = |i: usize, r: f32, y: f32| {
        let (c, sn) = ring[i % sides];
        Vec3::new(x + r * c, y, z + r * sn)
    };
    let sign = if clean.last().unwrap().0 >= clean[0].0 {
        1.0_f32
    } else {
        -1.0
    };
    for pair in clean.windows(2) {
        let [(y0, r0), (y1, r1)] = [pair[0], pair[1]];
        let dy = (y1 - y0) * sign;
        let dr = (r0 - r1) * sign;
        if r0 <= 1e-5 && r1 <= 1e-5 {
            continue;
        }
        for i in 0..sides {
            let j = (i + 1) % sides;
            let mid = turn + (i as f32 + 0.5) / sides as f32 * TAU;
            let normal = (Vec3::new(mid.cos(), 0.0, mid.sin()) * dy + Vec3::Y * dr).normalize_or_zero();
            if r0 <= 1e-5 {
                tri(
                    s,
                    paint,
                    [Vec3::new(x, y0, z), corner(j, r1, y1), corner(i, r1, y1)],
                    normal,
                );
            } else if r1 <= 1e-5 {
                tri(
                    s,
                    paint,
                    [corner(i, r0, y0), corner(j, r0, y0), Vec3::new(x, y1, z)],
                    normal,
                );
            } else {
                quad(
                    s,
                    paint,
                    [
                        corner(i, r0, y0),
                        corner(j, r0, y0),
                        corner(j, r1, y1),
                        corner(i, r1, y1),
                    ],
                    normal,
                );
            }
        }
    }
    let (y_bot, r_bot) = clean[0];
    if r_bot > 1e-5 {
        let center = Vec3::new(x, y_bot, z);
        for i in 0..sides {
            let j = (i + 1) % sides;
            tri(
                s,
                paint,
                [center, corner(i, r_bot, y_bot), corner(j, r_bot, y_bot)],
                -Vec3::Y * sign,
            );
        }
    }
    let (y_top, r_top) = *clean.last().unwrap();
    if r_top > 1e-5 {
        let center = Vec3::new(x, y_top, z);
        for i in 0..sides {
            let j = (i + 1) % sides;
            tri(
                s,
                paint,
                [center, corner(j, r_top, y_top), corner(i, r_top, y_top)],
                Vec3::Y * sign,
            );
        }
    }
}

/// A marble colonnette with its base and capital.
pub fn colonnette(s: &mut Scene, paint: Ink, cap: Ink, at: Vec3, height: f32, r: f32) {
    let (p, y) = ([at.x, at.z], at.y);
    lathe(
        s,
        paint,
        p,
        &[
            (y, r * 1.7),
            (y + r * 1.4, r * 1.7),
            (y + r * 2.4, r),
            (y + height - r * 3.6, r),
        ],
        8,
        0.0,
    );
    lathe(
        s,
        cap,
        p,
        &[
            (y + height - r * 3.6, r),
            (y + height - r * 1.2, r * 2.0),
            (y + height - r * 1.2, r * 2.2),
            (y + height, r * 2.2),
        ],
        8,
        0.4,
    );
}

/// The marble gablet that caps a buttress: a small triangle with a raised rim and a knob.
pub fn gablet(s: &mut Scene, f: Face, u: f32, v: f32, width: f32, rise: f32, depth: f32) {
    let half = width / 2.0;
    prism(
        s,
        MARBLE,
        f,
        &[[u - half, v], [u + half, v], [u, v + rise]],
        [0.0, depth],
    );
    poly(
        s,
        C(0xbab7af),
        f,
        &[
            [u - half * 0.55, v + rise * 0.18],
            [u + half * 0.55, v + rise * 0.18],
            [u, v + rise * 0.7],
        ],
        depth + 0.01,
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            VEINED,
            f,
            [u + side * (half + 0.04), v],
            [u, v + rise + 0.03],
            0.08,
            [depth, depth + 0.07],
        );
    }
    slab(
        s,
        VEINED,
        f,
        [u - half - 0.06, u + half + 0.06],
        [v - 0.1, v + 0.02],
        [0.0, depth + 0.08],
    );
    slab(
        s,
        MARBLE,
        f,
        [u - 0.07, u + 0.07],
        [v + rise, v + rise + 0.18],
        [depth - 0.1, depth + 0.06],
    );
}

/// A pinnacle: a cap, a spirelet and a knob, standing on `at`.
pub fn pinnacle(s: &mut Scene, paint: Ink, at: Vec3, r: f32, height: f32) {
    let (p, y) = ([at.x, at.z], at.y);
    let turn = PI / 8.0;
    lathe(
        s,
        paint,
        p,
        &[
            (y, r),
            (y + height * 0.08, r * 1.25),
            (y + height * 0.16, r),
            (y + height * 0.34, r * 0.92),
            (y + height * 0.4, r * 0.6),
            (y + height * 0.86, 0.05),
            (y + height * 0.9, r * 0.28),
            (y + height * 0.95, 0.04),
            (y + height, 0.02),
        ],
        8,
        turn,
    );
    // Little gables round the foot of the spirelet.
    for i in 0..4 {
        let out = Vec3::new((i as f32 * PI / 2.0).cos(), 0.0, (i as f32 * PI / 2.0).sin());
        let f = Face::new(at + out * r * 0.9, out);
        prism(
            s,
            paint,
            f,
            &[
                [-r * 0.55, height * 0.34],
                [r * 0.55, height * 0.34],
                [0.0, height * 0.55],
            ],
            [-r * 0.3, 0.03],
        );
    }
}

/// The crockets up a slope: small knobs every so often from `a` to `b`.
pub fn crockets(s: &mut Scene, f: Face, a: [f32; 2], b: [f32; 2], every: f32, d: f32) {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let count = (a.distance(b) / every) as usize;
    let mut side = (b - a).normalize_or_zero().perp();
    if side.y < 0.0 {
        side = -side;
    }
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32) + side * 0.14;
        slab(
            s,
            MARBLE,
            f,
            [p.x - 0.07, p.x + 0.07],
            [p.y - 0.08, p.y + 0.09],
            [d - 0.14, d],
        );
    }
}

/// A cross with three knobs at the end of each arm, `height` tall, standing on `at` and facing `out`.
pub fn cross(s: &mut Scene, paint: Ink, at: Vec3, out: Vec3, height: f32) {
    let f = Face::new(at, out);
    let (t, arm) = (height * 0.06, height * 0.3);
    let level = height * 0.66;
    slab(s, paint, f, [-t, t], [0.0, height], [-t, t]);
    slab(s, paint, f, [-arm, arm], [level - t, level + t], [-t, t]);
    for [u, v] in [[-arm, level], [arm, level], [0.0, height]] {
        for [du, dv] in [[0.0, 1.0], [1.0, 0.0], [-1.0, 0.0], [0.0, -1.0]] {
            let (u, v) = (u + du * t * 1.4, v + dv * t * 1.4);
            slab(s, paint, f, [u - t, u + t], [v - t, v + t], [-t, t]);
        }
    }
}

/// A wall from `a` to `b` on the plan, `thick` metres back from that line towards `inside`, faced differently on
/// its two sides.
#[allow(clippy::too_many_arguments)]
pub fn wall(
    s: &mut Scene,
    a: [f32; 2],
    b: [f32; 2],
    inside: [f32; 2],
    thick: f32,
    [y0, y1]: [f32; 2],
    outer: Ink,
    inner: Ink,
) {
    let (a, b, inside) = (Vec2::from(a), Vec2::from(b), Vec2::from(inside));
    let mut out = (b - a).normalize().perp();
    if out.dot(inside - a) > 0.0 {
        out = -out;
    }
    let p = |q: Vec2, back: f32, y: f32| Vec3::new(q.x - out.x * back, y, q.y - out.y * back);
    let n = Vec3::new(out.x, 0.0, out.y);
    quad(
        s,
        outer,
        [p(a, 0.0, y0), p(b, 0.0, y0), p(b, 0.0, y1), p(a, 0.0, y1)],
        n,
    );
    quad(
        s,
        inner,
        [p(a, thick, y0), p(b, thick, y0), p(b, thick, y1), p(a, thick, y1)],
        -n,
    );
    quad(
        s,
        outer,
        [p(a, 0.0, y1), p(b, 0.0, y1), p(b, thick, y1), p(a, thick, y1)],
        Vec3::Y,
    );
    quad(
        s,
        outer,
        [p(a, 0.0, y0), p(b, 0.0, y0), p(b, thick, y0), p(a, thick, y0)],
        Vec3::NEG_Y,
    );
    let along = Vec3::new(b.x - a.x, 0.0, b.y - a.y).normalize();
    for (q, way) in [(a, -along), (b, along)] {
        quad(
            s,
            outer,
            [p(q, 0.0, y0), p(q, thick, y0), p(q, thick, y1), p(q, 0.0, y1)],
            way,
        );
    }
}

/// The shadow lines of clapboards on a wall, one `every` so many metres.
pub fn clapboards(s: &mut Scene, paint: Ink, f: Face, u: [f32; 2], [low, high]: [f32; 2], every: f32) {
    for i in 1..((high - low) / every) as usize {
        let v = low + i as f32 * every;
        slab(s, paint, f, u, [v - 0.012, v], [-0.002, 0.012]);
    }
}

/// A flat-headed sash window in a white surround, with a sill.
pub fn sash(s: &mut Scene, f: Face, u: f32, v: f32, width: f32, height: f32) {
    let h = width / 2.0;
    slab(
        s,
        MARBLE,
        f,
        [u - h - 0.1, u + h + 0.1],
        [v - 0.08, v + height + 0.1],
        [0.0, 0.06],
    );
    panel(s, PANE, f, [u - h, u + h], [v, v + height], 0.07);
    slab(
        s,
        MARBLE,
        f,
        [u - h - 0.002, u + h + 0.002],
        [v + height / 2.0 - 0.03, v + height / 2.0 + 0.03],
        [0.068, 0.09],
    );
    slab(
        s,
        MARBLE,
        f,
        [u - 0.02, u + 0.02],
        [v - 0.002, v + height + 0.002],
        [0.067, 0.085],
    );
    slab(
        s,
        MARBLE,
        f,
        [u - h - 0.2, u + h + 0.2],
        [v - 0.2, v - 0.06],
        [0.0, 0.14],
    );
}

/// A closed hipped roof over `[x0, x1, z0, z1]`, from the eaves up to a flat deck or a ridge, `inset` metres in.
pub fn hip(s: &mut Scene, paint: Ink, [x0, x1, z0, z1]: [f32; 4], (eave, top): (f32, f32), inset: [f32; 2]) {
    let ring = |dx: f32, dz: f32, y: f32| {
        [
            [x0 + dx, z0 + dz],
            [x1 - dx, z0 + dz],
            [x1 - dx, z1 - dz],
            [x0 + dx, z1 - dz],
        ]
        .map(|[x, z]| Vec3::new(x, y, z))
    };
    let dx = inset[0].min((x1 - x0) * 0.5 - 1e-4);
    let dz = inset[1].min((z1 - z0) * 0.5 - 1e-4);
    let (low, high) = (ring(-0.35, -0.35, eave), ring(dx, dz, top));
    let mid_x = (x0 + x1) / 2.0;
    let mid_z = (z0 + z1) / 2.0;
    let above = Vec3::new(mid_x, top + 40.0, mid_z);
    for i in 0..4 {
        sheet3(s, paint, &[low[i], low[(i + 1) % 4], high[(i + 1) % 4], high[i]], above);
    }
    sheet3(s, paint, &high, above);
    sheet3(s, paint, &low, Vec3::new(mid_x, eave - 40.0, mid_z));
    cube(
        s,
        MARBLE,
        [x0 - 0.3, x1 + 0.3],
        [eave - 0.3, eave - 0.02],
        [z0 - 0.3, z1 + 0.3],
    );
}

/// Sash windows in a row on a face, at each of `us`.
pub fn sashes(s: &mut Scene, f: Face, us: &[f32], v: f32, width: f32, height: f32) {
    for &u in us {
        sash(s, f, u, v, width, height);
    }
}
