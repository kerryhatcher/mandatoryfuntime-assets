//! What old houses have in common: walls that are turned on the map, sash windows, doors, columns, mouldings, railings,
//! roofs and chimneys. Each house gives its own sizes and colours.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::{
    kit::{Frame, Model},
    outdoors::{post_plan, steps},
    shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{Mat, Scene},
    map,
};

/// How far a sheet is told to look, so that its side is plain.
const FAR: f32 = 900.0;
const GREY: Ink = C(0x25282a);

/// The axes of a house: `u` to the right along its front as seen from outside, and `v` in from the front.
#[derive(Clone, Copy)]
pub struct Site(pub Frame);

impl Site {
    /// `angle` is that of the front on the map, in degrees: 0 when the front faces the way of +z.
    pub fn new(x: f32, z: f32, angle: f32) -> Site {
        let (sin, cos) = angle.to_radians().sin_cos();
        Site(Frame {
            origin: Vec2::new(x, z),
            u: Vec2::new(cos, sin),
            v: Vec2::new(sin, -cos),
        })
    }
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        self.0.at(u, v)
    }
    pub fn p3(&self, u: f32, y: f32, v: f32) -> Vec3 {
        let p = self.at(u, v);
        Vec3::new(p.x, y, p.y)
    }
    /// The outline of `[u0, v0, u1, v1]`.
    pub fn plan(&self, r: [f32; 4]) -> Vec<[f32; 2]> {
        self.0.rect(r)
    }
    pub fn outline(&self, corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
        self.0.outline(corners)
    }
    /// A direction on the ground.
    pub fn turned(&self, way: Vec2) -> Vec3 {
        let way = self.0.u * way.x + self.0.v * way.y;
        Vec3::new(way.x, 0.0, way.y)
    }
    pub fn cuboid(&self, s: &mut Scene, paint: Ink, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], [v0, v1]: [f32; 2]) {
        block(
            s,
            paint,
            self.p3((u0 + u1) / 2.0, (y0 + y1) / 2.0, (v0 + v1) / 2.0),
            self.turned(Vec2::X),
            Vec3::new(u1 - u0, y1 - y0, v1 - v0),
        );
    }
    /// A wall that faces the street.
    pub fn facing(&self, v: f32) -> Face {
        Face::new(self.p3(0.0, 0.0, v), self.turned(-Vec2::Y))
    }
    /// A wall at the back. Its own `u` is `-u`.
    pub fn behind(&self, v: f32) -> Face {
        Face::new(self.p3(0.0, 0.0, v), self.turned(Vec2::Y))
    }
    /// A wall at the right. Its own `u` is `v`.
    pub fn right(&self, u: f32) -> Face {
        Face::new(self.p3(u, 0.0, 0.0), self.turned(Vec2::X))
    }
    /// A wall at the left. Its own `u` is `-v`.
    pub fn left(&self, u: f32) -> Face {
        Face::new(self.p3(u, 0.0, 0.0), self.turned(-Vec2::X))
    }
    /// The face over a line that goes from left to right as seen from outside, and half its length.
    pub fn between(&self, a: [f32; 2], b: [f32; 2]) -> (Face, f32) {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let (d, middle) = ((b - a).normalize(), (a + b) / 2.0);
        (
            Face::new(self.p3(middle.x, 0.0, middle.y), self.turned(Vec2::new(d.y, -d.x))),
            a.distance(b) / 2.0,
        )
    }
    /// A closed moulding that runs along a line, between two distances out from it.
    pub fn run(&self, s: &mut Scene, paint: Ink, line: &[[f32; 2]], [near, far]: [f32; 2], [low, high]: [f32; 2]) {
        if line.len() < 2 || (far - near).abs() <= 1e-5 || (high - low).abs() <= 1e-5 {
            return;
        }
        let mut pts = line.to_vec();
        // Split a closed loop slightly at the seam so it remains a genus-0 closed solid.
        if pts.len() >= 3 && Vec2::from(pts[0]).distance(Vec2::from(*pts.last().unwrap())) < 1e-4 {
            let p0 = Vec2::from(pts[0]);
            let p1 = Vec2::from(pts[1]);
            let pn = Vec2::from(pts[pts.len() - 2]);
            let eps = 0.002;
            if p0.distance(p1) > eps * 4.0 && p0.distance(pn) > eps * 4.0 {
                pts[0] = (p0 + (p1 - p0).normalize() * eps).to_array();
                let last = pts.len() - 1;
                pts[last] = (p0 + (pn - p0).normalize() * eps).to_array();
            }
        }
        let (a, b) = (offset(&pts, near), offset(&pts, far));
        let at = |p: [f32; 2], y: f32| self.p3(p[0], y, p[1]);
        for i in 1..pts.len() {
            let j = i - 1;
            let middle = at(pts[i], low).lerp(at(pts[j], low), 0.5);
            let out = (at(b[i], low) + at(b[j], low) - at(a[i], low) - at(a[j], low)).normalize_or_zero() * FAR;
            sheet3(
                s,
                paint,
                &[at(b[j], low), at(b[i], low), at(b[i], high), at(b[j], high)],
                middle + out,
            );
            sheet3(
                s,
                paint,
                &[at(a[j], low), at(a[i], low), at(a[i], high), at(a[j], high)],
                middle - out,
            );
            sheet3(
                s,
                paint,
                &[at(a[j], high), at(a[i], high), at(b[i], high), at(b[j], high)],
                middle + Vec3::Y * FAR,
            );
            sheet3(
                s,
                paint,
                &[at(a[j], low), at(a[i], low), at(b[i], low), at(b[j], low)],
                middle - Vec3::Y * FAR,
            );
        }
        let last = pts.len() - 1;
        for (end, next) in [(0, 1), (last, last - 1)] {
            let away = (at(pts[end], low) - at(pts[next], low)).normalize_or_zero() * FAR;
            sheet3(
                s,
                paint,
                &[at(a[end], low), at(b[end], low), at(b[end], high), at(a[end], high)],
                at(pts[end], low) + away,
            );
        }
    }
    /// A thin closed level slab, with its face at `y` facing `up`.
    pub fn level(&self, s: &mut Scene, paint: Ink, corners: &[[f32; 2]], y: f32, up: bool) {
        if corners.len() < 3 {
            return;
        }
        let thick = 0.04;
        let raw_top: Vec<_> = corners.iter().map(|&[u, v]| self.p3(u, y, v)).collect();
        let raw_c = raw_top.iter().copied().sum::<Vec3>() / raw_top.len() as f32;
        let hash = ((raw_c.x * 13.0).round() as i32)
            .wrapping_mul(31)
            .wrapping_add(((raw_c.z * 17.0).round() as i32).wrapping_mul(17))
            .wrapping_add((y * 23.0).round() as i32);
        let dy = (hash.unsigned_abs() % 7) as f32 * 0.0004 * if up { 1.0 } else { -1.0 };
        let (y_top, y_bot) = if up {
            (y + dy, y - thick + dy)
        } else {
            (y + thick + dy, y + dy)
        };
        let top: Vec<_> = corners.iter().map(|&[u, v]| self.p3(u, y_top, v)).collect();
        let bot: Vec<_> = corners.iter().map(|&[u, v]| self.p3(u, y_bot, v)).collect();
        let center = top.iter().copied().sum::<Vec3>() / top.len() as f32;
        sheet3(s, paint, &top, center + Vec3::Y * FAR);
        sheet3(s, paint, &bot, center - Vec3::Y * FAR);
        for i in 0..top.len() {
            let j = (i + 1) % top.len();
            let mid = (top[i] + top[j]) * 0.5;
            let edge = (top[j] - top[i]).with_y(0.0);
            let mut n = Vec3::new(edge.z, 0.0, -edge.x).normalize_or_zero();
            if n.dot(mid - center) < 0.0 {
                n = -n;
            }
            quad(s, paint, [bot[i], bot[j], top[j], top[i]], n);
        }
    }
    /// A closed slope of a roof between corners `[u, y, v]`, with its underside and perimeter fascia.
    pub fn slope(&self, s: &mut Scene, [top, under]: [Ink; 2], corners: &[[f32; 3]]) {
        if corners.len() < 3 {
            return;
        }
        let raw: Vec<_> = corners.iter().map(|&[u, y, v]| self.p3(u, y, v)).collect();
        let center = raw.iter().copied().sum::<Vec3>() / raw.len() as f32;
        let hash = ((center.x * 13.0).round() as i32)
            .wrapping_mul(31)
            .wrapping_add(((center.z * 17.0).round() as i32).wrapping_mul(17))
            .wrapping_add((center.y * 23.0).round() as i32);
        let dy = (hash.unsigned_abs() % 7) as f32 * 0.0004;
        let pts: Vec<_> = raw.into_iter().map(|c| c + Vec3::Y * dy).collect();
        let below: Vec<_> = pts.iter().map(|&c| c - Vec3::Y * 0.05).collect();
        let center = center + Vec3::Y * dy;
        sheet3(s, top, &pts, center + Vec3::Y * FAR);
        sheet3(s, under, &below, center - Vec3::Y * FAR);
        for i in 0..pts.len() {
            let j = (i + 1) % pts.len();
            let mid = (pts[i] + pts[j]) * 0.5;
            let edge = (pts[j] - pts[i]).with_y(0.0);
            let mut n = Vec3::new(edge.z, 0.0, -edge.x).normalize_or_zero();
            if n.dot((mid - center).with_y(0.0)) < 0.0 {
                n = -n;
            }
            quad(s, under, [below[i], below[j], pts[j], pts[i]], n);
        }
    }
    /// A closed hipped roof with a slope on each side, from its eaves `[u0, v0, u1, v1]` up to a flat top or ridge.
    pub fn hip(&self, s: &mut Scene, paint: Ink, eaves: [f32; 4], top: [f32; 4], [low, high]: [f32; 2]) {
        let ring = |[u0, v0, u1, v1]: [f32; 4], y: f32| {
            [
                self.p3(u0, y, v0),
                self.p3(u1, y, v0),
                self.p3(u1, y, v1),
                self.p3(u0, y, v1),
            ]
        };
        let a = ring(eaves, low);
        let b = ring(top, high);
        let center = a.iter().copied().sum::<Vec3>() * 0.25;
        let above = center.with_y(high + FAR);
        for i in 0..4 {
            let j = (i + 1) % 4;
            sheet3(s, paint, &[a[i], a[j], b[j], b[i]], above);
        }
        if (top[2] - top[0]).abs() > 1e-4 && (top[3] - top[1]).abs() > 1e-4 {
            sheet3(s, paint, &b, above);
        }
        sheet3(s, paint, &a, center.with_y(low - FAR));
    }
    /// A closed roof of two slopes over `[u0, v0, u1, v1]`, its edges `over` past the walls, with closed wall prisms in its two ends. Its
    /// ridge runs in from the street if `deep`, and along the front if not. `ink` is for the roof, its underside and the wall.
    pub fn gable(
        &self,
        s: &mut Scene,
        ink: [Ink; 3],
        [u0, v0, u1, v1]: [f32; 4],
        deep: bool,
        [low, high]: [f32; 2],
        over: f32,
    ) {
        let place = |across: f32, y: f32, along: f32| {
            if deep { [across, y, along] } else { [along, y, across] }
        };
        let ([a, b], [near, far]) = if deep {
            ([u0, u1], [v0, v1])
        } else {
            ([v0, v1], [u0, u1])
        };
        let middle = (a + b) / 2.0;
        let pt = |across: f32, y: f32, along: f32| {
            let [u, y, v] = place(across, y, along);
            self.p3(u, y, v)
        };
        let thick = 0.05;
        let (ln, lf) = (pt(a, low, near), pt(a, low, far));
        let (rn, rf) = (pt(b, low, near), pt(b, low, far));
        let (mn, mf) = (pt(middle, high, near), pt(middle, high, far));
        let (ln_b, lf_b) = (ln - Vec3::Y * thick, lf - Vec3::Y * thick);
        let (rn_b, rf_b) = (rn - Vec3::Y * thick, rf - Vec3::Y * thick);
        let (mn_b, mf_b) = (mn - Vec3::Y * thick, mf - Vec3::Y * thick);
        let mid_c = (mn + mf) * 0.5;
        // Single closed folded roof shell (zero non-manifold ridge seams).
        sheet3(s, ink[0], &[ln, lf, mf, mn], mid_c + Vec3::Y * FAR);
        sheet3(s, ink[0], &[rn, rf, mf, mn], mid_c + Vec3::Y * FAR);
        sheet3(s, ink[1], &[ln_b, lf_b, mf_b, mn_b], mid_c - Vec3::Y * FAR);
        sheet3(s, ink[1], &[rn_b, rf_b, mf_b, mn_b], mid_c - Vec3::Y * FAR);
        let out_a = ((ln + lf) * 0.5 - mid_c).with_y(0.0).normalize_or_zero();
        let out_b = ((rn + rf) * 0.5 - mid_c).with_y(0.0).normalize_or_zero();
        quad(s, ink[1], [ln_b, lf_b, lf, ln], out_a);
        quad(s, ink[1], [rn_b, rf_b, rf, rn], out_b);
        let out_near = (mn - mf).with_y(0.0).normalize_or_zero();
        quad(s, ink[1], [ln_b, mn_b, mn, ln], out_near);
        quad(s, ink[1], [mn_b, rn_b, rn, mn], out_near);
        quad(s, ink[1], [lf_b, mf_b, mf, lf], -out_near);
        quad(s, ink[1], [mf_b, rf_b, rf, mf], -out_near);

        let shoulder = low + (high - low) * over / (middle - a) - 0.06;
        for (along, way) in [(near + over, -1.0_f32), (far - over, 1.0)] {
            let along = along + way * 0.004;
            let f = if deep {
                if way < 0.0 {
                    self.facing(along)
                } else {
                    self.behind(along)
                }
            } else if way < 0.0 {
                self.left(along)
            } else {
                self.right(along)
            };
            let flip = if (deep && way > 0.0) || (!deep && way < 0.0) {
                -1.0
            } else {
                1.0
            };
            let pts2 = [
                [(a + over) * flip, low - 0.1],
                [(b - over) * flip, low - 0.1],
                [(b - over) * flip, shoulder],
                [middle * flip, high - 0.06],
                [(a + over) * flip, shoulder],
            ];
            prism(s, ink[2], f, &pts2, [-0.06, 0.0]);
        }
    }
    /// A chimney with a stepped head: the middle, half its width and depth, and its foot and top.
    pub fn chimney(&self, s: &mut Scene, brick: Ink, [u, v]: [f32; 2], [w, d]: [f32; 2], [low, high]: [f32; 2]) {
        for (i, (more, y)) in [
            (0.0, [low, high - 0.5]),
            (0.06, [high - 0.502, high - 0.38]),
            (0.0, [high - 0.382, high - 0.24]),
            (0.07, [high - 0.242, high - 0.12]),
            (0.12, [high - 0.122, high]),
        ]
        .into_iter()
        .enumerate()
        {
            let e = if i == 2 { 0.001 } else { 0.0 };
            self.cuboid(
                s,
                brick,
                [u - w - more - e, u + w + more + e],
                y,
                [v - d - more - e, v + d + more + e],
            );
        }
        self.cuboid(
            s,
            C(0x231e1c),
            [u - w * 0.6, u + w * 0.6],
            [high - 0.002, high + 0.012],
            [v - d * 0.6, v + d * 0.6],
        );
    }
    /// What a player feels of a railing or a low wall along a line.
    pub fn rail(&self, a: [f32; 2], b: [f32; 2], half: f32, [low, high]: [f32; 2]) -> (Vec<[f32; 2]>, f32, f32) {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let side = (b - a).normalize().perp() * half;
        (
            self.outline(&[
                (a - side).into(),
                (b - side).into(),
                (b + side).into(),
                (a + side).into(),
            ]),
            low,
            high,
        )
    }
    /// What a player feels of a column.
    pub fn post(&self, [u, v]: [f32; 2], half: f32, [low, high]: [f32; 2]) -> (Vec<[f32; 2]>, f32, f32) {
        (post_plan(self.at(u, v), half), low, high)
    }
}

/// A line that goes from left to right as seen from outside, moved out by so much.
pub fn offset(line: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let way = |i: usize| {
        let d = (Vec2::from(line[i + 1]) - Vec2::from(line[i])).normalize();
        Vec2::new(d.y, -d.x)
    };
    let last = line.len() - 2;
    (0..line.len())
        .map(|i| {
            let (a, b) = (way(i.min(last)), way(i.saturating_sub(1).min(last)));
            let mid = (a + b).normalize();
            (Vec2::from(line[i]) + mid * by / mid.dot(a)).to_array()
        })
        .collect()
}

/// The colours of the wood on a house.
#[derive(Clone, Copy)]
pub struct Paint {
    pub trim: Ink,
    /// The shadow lines and panels of the trim.
    pub shade: Ink,
    pub shutter: Ink,
}

/// A sash window: how many panes across and up each half, whether it has shutters, and whether it has a small cornice.
#[derive(Clone, Copy)]
pub struct Sash {
    pub panes: [usize; 2],
    pub shutters: bool,
    pub cornice: bool,
}

pub fn window(s: &mut Scene, paint: &Paint, f: Face, [u, half]: [f32; 2], [foot, top]: [f32; 2], sash: Sash) {
    let Paint { trim, shutter, .. } = *paint;
    slab(
        s,
        trim,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot, top + 0.12],
        [0.0, 0.05],
    );
    slab(
        s,
        trim,
        f,
        [u - half - 0.13, u + half + 0.13],
        [foot - 0.08, foot + 0.002],
        [-0.001, 0.073],
    );
    if sash.cornice {
        slab(
            s,
            trim,
            f,
            [u - half - 0.16, u + half + 0.16],
            [top + 0.118, top + 0.19],
            [-0.001, 0.1],
        );
    }
    let middle = (foot + top) / 2.0;
    let [across, up] = sash.panes;
    for v in [[foot + 0.05, middle - 0.02], [middle + 0.02, top]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.04, u + half - 0.04], v, 0.056);
        for i in 1..across {
            let at = u - half + i as f32 * half * 2.0 / across as f32;
            slab(s, trim, f, [at - 0.011, at + 0.011], v, [0.048, 0.066]);
        }
        for i in 1..up {
            let at = v[0] + i as f32 * (v[1] - v[0]) / up as f32;
            slab(
                s,
                trim,
                f,
                [u - half + 0.04, u + half - 0.04],
                [at - 0.011, at + 0.011],
                [0.049, 0.064],
            );
        }
    }
    if sash.shutters {
        let wide = (half * 0.5).min(0.27);
        for way in [-1.0, 1.0] {
            let at = u + way * (half + 0.12 + wide);
            slab(s, shutter, f, [at - wide, at + wide], [foot, top + 0.05], [0.0, 0.06]);
            for v in [[foot + 0.08, middle - 0.04], [middle + 0.04, top - 0.03]] {
                slab(
                    s,
                    C(0x1a201f),
                    f,
                    [at - wide + 0.06, at + wide - 0.06],
                    v,
                    [0.058, 0.066],
                );
            }
        }
    }
}

/// A front door between narrow lights, under a row of panes and a flat cornice. `top` is that of the door itself, and
/// `door` its colour and that of its panels.
pub fn entrance(s: &mut Scene, paint: &Paint, f: Face, u: f32, [floor, top]: [f32; 2], door: [Ink; 2]) {
    let trim = paint.trim;
    slab(s, trim, f, [u - 1.1, u + 1.1], [floor, top + 0.55], [0.0, 0.05]);
    slab(
        s,
        trim,
        f,
        [u - 1.22, u + 1.22],
        [top + 0.548, top + 0.72],
        [-0.001, 0.14],
    );
    slab(s, trim, f, [u - 1.1, u + 1.1], [top + 0.02, top + 0.1], [0.048, 0.11]);
    for way in [-1.0, 1.0] {
        for at in [0.55, 1.02] {
            slab(
                s,
                trim,
                f,
                [u + way * at - 0.07, u + way * at + 0.07],
                [floor, top + 0.022],
                [0.046, 0.1],
            );
        }
        for i in 0..4 {
            let y = floor + 0.55 + i as f32 * (top - floor - 0.62) / 4.0;
            panel(
                s,
                M(Mat::Glass),
                f,
                [u + way * 0.785 - 0.13, u + way * 0.785 + 0.13],
                [y, y + (top - floor - 0.62) / 4.0 - 0.04],
                0.056,
            );
        }
    }
    for i in 0..6 {
        let at = u + (i as f32 - 2.5) * 0.34;
        panel(
            s,
            M(Mat::Glass),
            f,
            [at - 0.15, at + 0.15],
            [top + 0.15, top + 0.48],
            0.056,
        );
    }
    leaf(s, f, [u, 0.46], [floor, top], door);
}

/// A door with four sunk panels and a knob.
pub fn leaf(s: &mut Scene, f: Face, [u, half]: [f32; 2], [floor, top]: [f32; 2], [door, shade]: [Ink; 2]) {
    slab(s, door, f, [u - half, u + half], [floor + 0.02, top], [0.048, 0.065]);
    let tall = top - floor;
    for way in [-1.0, 1.0] {
        for v in [[0.09, 0.4], [0.47, 0.93]] {
            let at = u + way * half * 0.47;
            slab(
                s,
                shade,
                f,
                [at - half * 0.32, at + half * 0.32],
                v.map(|t| floor + tall * t),
                [0.063, 0.074],
            );
        }
    }
    slab(
        s,
        M(Mat::Metal),
        f,
        [u + half - 0.12, u + half - 0.07],
        [floor + 0.98, floor + 1.1],
        [0.063, 0.1],
    );
}

/// A closed shaft with twenty hollow flutes that narrows toward its top.
fn shaft(s: &mut Scene, paint: &Paint, c: Vec3, [low, high]: [f32; 2], r: f32) {
    const FLUTES: usize = 20;
    const RING: usize = 2 * FLUTES;
    let point = |i: usize, t: f32| {
        let i = i % RING;
        let a = TAU * i as f32 / RING as f32;
        let r = r * (1.0 - 0.1 * t - 0.13 * t * t - if i % 2 == 1 { 0.07 } else { 0.0 });
        c + Vec3::new(a.cos() * r, low + (high - low) * t, a.sin() * r)
    };
    for w in [0.0, 0.4, 0.75, 1.0].windows(2) {
        for i in 0..RING {
            let j = (i + 1) % RING;
            let corners = [point(i, w[0]), point(j, w[0]), point(j, w[1]), point(i, w[1])];
            let middle = corners.iter().sum::<Vec3>() / 4.0;
            sheet3(
                s,
                if i % 2 == 0 { paint.trim } else { paint.shade },
                &corners,
                middle + (middle - c).with_y(0.0) * FAR,
            );
        }
    }
    let bot_c = c + Vec3::Y * low;
    let top_c = c + Vec3::Y * high;
    for i in 0..RING {
        let j = (i + 1) % RING;
        tri(s, paint.trim, [bot_c, point(i, 0.0), point(j, 0.0)], Vec3::NEG_Y);
        tri(s, paint.trim, [top_c, point(j, 1.0), point(i, 1.0)], Vec3::Y);
    }
}

/// A Greek column: it has no base, and a cushion under a square slab.
pub fn doric(s: &mut Scene, paint: &Paint, site: &Site, [u, v]: [f32; 2], [low, high]: [f32; 2], r: f32) {
    let c = site.p3(u, 0.0, v);
    let neck = high - r;
    shaft(s, paint, c, [low, neck + 0.002], r);
    lathe(
        s,
        paint.trim,
        [c.x, c.z],
        &[
            (neck, 0.79),
            (neck + 0.12 * r, 0.79),
            (neck + 0.17 * r, 0.84),
            (neck + 0.47 * r, 1.16),
            (neck + 0.6 * r, 1.14),
        ]
        .map(|(y, x)| (y, x * r)),
        24,
        0.0,
    );
    site.cuboid(
        s,
        paint.trim,
        [u - r * 1.17, u + r * 1.17],
        [neck + 0.6 * r - 0.002, high],
        [v - r * 1.17, v + r * 1.17],
    );
}

/// A column on a round base, with two rows of leaves and a scroll at each corner of its head.
pub fn corinthian(s: &mut Scene, paint: &Paint, site: &Site, [u, v]: [f32; 2], [low, high]: [f32; 2], r: f32) {
    let c = site.p3(u, 0.0, v);
    let (foot, neck) = (low + 0.75 * r, high - 2.2 * r);
    site.cuboid(
        s,
        paint.trim,
        [u - r * 1.32, u + r * 1.32],
        [low, low + 0.25 * r + 0.002],
        [v - r * 1.32, v + r * 1.32],
    );
    lathe(
        s,
        paint.trim,
        [c.x, c.z],
        &[
            (0.25, 1.28),
            (0.4, 1.3),
            (0.47, 1.12),
            (0.55, 1.12),
            (0.62, 1.18),
            (0.75, 1.0),
        ]
        .map(|(y, x)| (low + y * r, x * r)),
        20,
        0.0,
    );
    shaft(s, paint, c, [foot - 0.002, neck + 0.002], r);
    lathe(
        s,
        paint.shade,
        [c.x, c.z],
        &[(0.0, 0.86), (0.08, 0.86), (0.1, 0.76), (1.4, 0.84), (1.95, 1.05)].map(|(y, x)| (neck + y * r, x * r)),
        16,
        0.0,
    );
    let leaf = |s: &mut Scene, a: f32, y: [f32; 2], out: [f32; 2], wide: f32| {
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let (from, to) = (
            c + way * out[0] * r + Vec3::Y * (neck + y[0] * r),
            c + way * out[1] * r + Vec3::Y * (neck + y[1] * r),
        );
        let along = (to - from).normalize();
        let side = Vec3::Y.cross(way);
        ink(s, paint.trim, |b| {
            b.tilted_block(
                (from + to) / 2.0,
                along,
                side.cross(along),
                Vec3::new(from.distance(to), 0.09 * r, wide * r),
            )
        });
        // The tip of the leaf curls over.
        block(
            s,
            paint.trim,
            to + way * 0.07 * r,
            way,
            Vec3::new(0.24, 0.13, wide * 0.8) * r,
        );
    };
    let turn = site.0.u.y.atan2(site.0.u.x);
    for i in 0..8 {
        let a = turn + TAU * i as f32 / 8.0;
        leaf(s, a, [0.1, 0.72], [0.82, 1.0], 0.5);
        leaf(s, a + TAU / 16.0, [0.5, 1.3], [0.84, 1.08], 0.46);
    }
    for i in 0..4 {
        leaf(s, turn + TAU * (i as f32 + 0.5) / 4.0, [1.1, 1.85], [0.95, 1.45], 0.3);
    }
    site.cuboid(
        s,
        paint.trim,
        [u - r * 1.22, u + r * 1.22],
        [neck + 1.95 * r - 0.002, high],
        [v - r * 1.22, v + r * 1.22],
    );
}

/// A square post with a foot and a head.
pub fn pillar(s: &mut Scene, paint: &Paint, site: &Site, [u, v]: [f32; 2], [low, high]: [f32; 2], half: f32) {
    let step = half * 0.45;
    let mut part = |paint: Ink, more: f32, y: [f32; 2]| {
        site.cuboid(
            s,
            paint,
            [u - half - more, u + half + more],
            y,
            [v - half - more, v + half + more],
        )
    };
    part(paint.trim, 0.0, [low + step - 0.002, high - step * 1.6 + 0.002]);
    part(paint.trim, half * 0.18, [low, low + step]);
    part(paint.shade, half * 0.1, [high - step * 1.6, high - step * 0.7 + 0.002]);
    part(paint.trim, half * 0.24, [high - step * 0.7, high]);
}

/// Balusters between two rails along a line, with the foot of the railing at `y`.
pub fn balusters(s: &mut Scene, paint: Ink, site: &Site, line: &[[f32; 2]], y: f32) {
    for (seg, w) in line.windows(2).enumerate() {
        let (f, half) = site.between(w[0], w[1]);
        let dz = (seg % 2) as f32 * 0.0004;
        slab(
            s,
            paint,
            f,
            [-half, half],
            [y + 0.06 + dz, y + 0.14 + dz],
            [-0.05, 0.05],
        );
        slab(
            s,
            paint,
            f,
            [-half, half],
            [y + 0.74 + dz, y + 0.84 + dz],
            [-0.07, 0.07],
        );
        let count = ((half * 2.0 / 0.2).round() as usize).max(1);
        for i in 0..count {
            let p = f.p(-half + (i as f32 + 0.5) * half * 2.0 / count as f32, 0.0, 0.0);
            lathe(
                s,
                paint,
                [p.x, p.z],
                &[
                    (y + 0.135, 0.042),
                    (y + 0.2, 0.042),
                    (y + 0.34, 0.057),
                    (y + 0.54, 0.028),
                    (y + 0.62, 0.043),
                    (y + 0.745, 0.043),
                ],
                6,
                0.0,
            );
        }
    }
}

/// The board over a span between two posts, its lower edge a low arch. `paint` is for its faces and its edge, and `y` is
/// where the arch springs, how far it rises, and the top of the board.
pub fn arch_board(s: &mut Scene, paint: [Ink; 2], f: Face, [a, b]: [f32; 2], y: [f32; 3]) {
    const PARTS: usize = 16;
    let edge = |i: usize| {
        let t = i as f32 / PARTS as f32;
        [
            a + (b - a) * t,
            y[0] + y[1] * (1.0 - (t * 2.0 - 1.0).powi(2)).max(0.0).sqrt(),
        ]
    };
    for i in 0..PARTS {
        let ([u0, y0], [u1, y1]) = (edge(i), edge(i + 1));
        for (d, out) in [(0.05, f.out), (-0.05, -f.out)] {
            quad(
                s,
                paint[0],
                [f.p(u0, y0, d), f.p(u1, y1, d), f.p(u1, y[2], d), f.p(u0, y[2], d)],
                out,
            );
        }
        let slope = f.right * (y1 - y0) - Vec3::Y * (u1 - u0);
        quad(
            s,
            paint[1],
            [
                f.p(u0, y0, -0.05),
                f.p(u1, y1, -0.05),
                f.p(u1, y1, 0.05),
                f.p(u0, y0, 0.05),
            ],
            slope.normalize(),
        );
        quad(
            s,
            paint[0],
            [
                f.p(u0, y[2], -0.05),
                f.p(u1, y[2], -0.05),
                f.p(u1, y[2], 0.05),
                f.p(u0, y[2], 0.05),
            ],
            Vec3::Y,
        );
    }
    for (u, y_bot, n) in [(a, y[0], -f.right), (b, y[0], f.right)] {
        quad(
            s,
            paint[1],
            [
                f.p(u, y_bot, -0.05),
                f.p(u, y_bot, 0.05),
                f.p(u, y[2], 0.05),
                f.p(u, y[2], -0.05),
            ],
            n,
        );
    }
}

/// A lantern that hangs on a rod from `top`.
pub fn lantern(s: &mut Scene, p: Vec3, top: f32) {
    let at = [p.x, p.z];
    drum(s, GREY, at, (p.y + 0.38, 0.012), (top, 0.012), 4, 0.0);
    drum(s, M(Mat::LitGlass), at, (p.y, 0.08), (p.y + 0.28, 0.14), 6, 0.0);
    drum(s, GREY, at, (p.y + 0.278, 0.16), (p.y + 0.4, 0.03), 6, 0.0);
}

/// An urn with a plant in it, standing at `p`.
pub fn urn(s: &mut Scene, paint: Ink, p: Vec3, tall: f32) {
    let profile = [
        (0.0, 0.3),
        (0.12, 0.3),
        (0.16, 0.14),
        (0.32, 0.13),
        (0.46, 0.34),
        (0.8, 0.45),
        (0.88, 0.4),
        (0.96, 0.52),
        (1.0, 0.49),
    ]
    .map(|(y, r)| (p.y + y * tall, r * tall));
    lathe(s, paint, [p.x, p.z], &profile, 14, 0.0);
    s.mat(Mat::DarkLeaf)
        .tuft(p + Vec3::Y * tall * 1.1, Vec3::new(0.4, 0.26, 0.4) * tall);
}

/// Iron rails up a flight of steps: upright bars under a sloping rail, along points `[u, height of the step, v]`.
pub fn iron_rail(s: &mut Scene, site: &Site, line: &[[f32; 3]]) {
    let every = 0.14;
    for (seg_idx, w) in line.windows(2).enumerate() {
        let (a, b) = (site.p3(w[0][0], w[0][1], w[0][2]), site.p3(w[1][0], w[1][1], w[1][2]));
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize();
        let dz = (seg_idx % 2) as f32 * 0.0006;
        for y in [0.12, 0.86] {
            ink(s, GREY, |batch| {
                batch.tilted_block(
                    (a + b) / 2.0 + Vec3::Y * y,
                    along,
                    side.cross(along),
                    Vec3::new(a.distance(b), 0.04 + dz, 0.04 + dz),
                )
            });
        }
        let count = ((a.distance(b) / every).round() as usize).max(1);
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            block(
                s,
                GREY,
                p + Vec3::Y * 0.49,
                along.with_y(0.0).normalize(),
                Vec3::new(0.018, 0.72, 0.018),
            );
        }
    }
}

/// Boards on a wall, with trim at its corners and its top, over a foot of brick or plaster. `inks` are those of the boards,
/// the line under each, the trim and the foot, and `y` is where the foot begins, where the boards do, and their top.
pub fn siding(s: &mut Scene, [board, line, trim, foot]: [Ink; 4], f: Face, across: [f32; 2], y: [f32; 3]) {
    let [ground, low, high] = y;
    let hash = ((f.at.x * 13.0).round() as i32)
        .wrapping_mul(31)
        .wrapping_add(((f.at.z * 17.0).round() as i32).wrapping_mul(19))
        .wrapping_add((f.out.x * 7.0 + f.out.z * 11.0).round() as i32);
    let dz = (hash.unsigned_abs() % 7) as f32 * 0.0003;
    // The boards end under the trim at the corners: ending with it, the two would flicker.
    let boards = [across[0].min(across[1]) + 0.03, across[0].max(across[1]) - 0.03];
    slab(s, board, f, boards, [low - dz, high - 0.03 - dz], [-0.001, 0.012]);
    clapboards(
        s,
        line,
        f.moved(0.0, 0.0, 0.011),
        boards,
        [low - dz, high - 0.18 - dz],
        0.13,
    );
    slab(
        s,
        trim,
        f,
        across,
        [high - 0.182 - dz, high - 0.001 - dz],
        [-0.002 - dz, 0.05 - dz],
    );
    for (at, way) in [(across[0], 1.0f32), (across[1], -1.0)] {
        slab(
            s,
            trim,
            f,
            [at.min(at + way * 0.11), at.max(at + way * 0.11)],
            [low - 0.001 - dz, high - 0.178 - dz],
            [-0.0015 - dz, 0.045 - dz],
        );
    }
    slab(
        s,
        foot,
        f,
        across,
        [ground, low + 0.001 - dz],
        [-0.0025 - dz, 0.006 - dz],
    );
}

/// A roof with a slope on every side, and at both ends of its ridge a small upright gable over the slope there. It runs in
/// from the street over the eaves `[u0, v0, u1, v1]`. `y` is that of the eaves, of the foot of the front gable and that of
/// the back, and of the ridge. `ends` is how far in the two gables stand. `ink` is for the roof, its trim and the gables.
pub fn gablets(s: &mut Scene, site: &Site, ink: [Ink; 3], [u0, v0, u1, v1]: [f32; 4], y: [f32; 4], ends: [f32; 2]) {
    let [low, front, back, top] = y;
    let (middle, half) = ((u0 + u1) / 2.0, (u1 - u0) / 2.0);
    let wide = |y: f32| half * (top - y) / (top - low);
    let (paint, over) = ([ink[0], ink[1]], 0.3);
    for way in [-1.0, 1.0] {
        let at = |half: f32, y: f32, v: f32| [middle + way * half, y, v];
        site.slope(
            s,
            paint,
            &[
                at(wide(front), front, ends[0]),
                at(half, low, v0),
                at(half, low, v1),
                at(wide(back), back, ends[1]),
                at(0.0, top, ends[1] + over),
                at(0.0, top, ends[0] - over),
            ],
        );
    }
    for (v, edge, foot, f) in [
        (ends[0], v0, front, site.facing(ends[0])),
        (ends[1], v1, back, site.behind(ends[1])),
    ] {
        let half_here = wide(foot);
        site.slope(
            s,
            paint,
            &[
                [u0, low, edge],
                [u1, low, edge],
                [middle + half_here, foot, v],
                [middle - half_here, foot, v],
            ],
        );
        let u = if f.right.dot(site.turned(Vec2::X)) > 0.0 {
            middle
        } else {
            -middle
        };
        poly(
            s,
            ink[2],
            f,
            &[[u - half_here, foot], [u + half_here, foot], [u, top - 0.05]],
            0.0,
        );
        for way in [-1.0, 1.0] {
            bar(
                s,
                ink[1],
                f,
                [u + way * half_here, foot + 0.02],
                [u, top - 0.08],
                0.18,
                [over - 0.05, over],
            );
        }
    }
}

/// Steps with nothing beside them: nobody steps off at their sides, or walks into the ends of their treads.
pub fn flight(m: &mut Model, foot: Vec2, head: Vec2, wide: f32, rise: [f32; 2], mat: Mat) {
    steps(m, foot, head, wide, rise, mat);
    sides(m, foot, head, wide + 0.1, 0.1, rise);
}

/// What a player feels at both sides of a flight of steps, `apart` from each other.
pub fn sides(m: &mut Model, foot: Vec2, head: Vec2, apart: f32, thick: f32, [low, high]: [f32; 2]) {
    let pieces = (foot.distance(head) / 0.4).ceil().max(1.0) as usize;
    let part = |i: usize| i as f32 / pieces as f32;
    for side in [-1.0, 1.0] {
        let by = (head - foot).normalize().perp() * side * apart / 2.0;
        for i in 0..pieces {
            let (a, b) = (foot.lerp(head, part(i)) + by, foot.lerp(head, part(i + 1)) + by);
            // High enough for one who comes down a bank beside the steps too.
            let ground = map::ground(a + by.normalize() * 0.4).max(map::ground(b + by.normalize() * 0.4));
            m.edge(
                a,
                b,
                thick,
                low - 0.8,
                (low + (high - low) * part(i + 1)).max(ground) + 0.6,
            );
        }
    }
}
