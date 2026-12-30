//! The pieces that the building and its grounds are made of: walls with arches through them, columns, rings of
//! stone round the building and lamp posts.

use super::*;
use crate::city::world::art::Rgb;

pub(super) const STONE: Rgb = 0xc2baa8;
pub(super) const PALE: Rgb = 0xd2cab6;
pub(super) const WORN: Rgb = 0x928d81;
pub(super) const JOINT: Rgb = 0xa49d8e;
pub(super) const SHADE: Rgb = 0xaaa393;
pub(super) const FRAME: Rgb = 0xdcd6be;
pub(super) const GLASS: Rgb = 0x2d3237;
pub(super) const IRON: Rgb = 0x1e2320;
pub(super) const BRICK: Rgb = 0x82412f;
pub(super) const STUCCO: Rgb = 0xcdc3ac;

/// An upright face: a point of the plan, and the level directions to the right of it and out of it.
#[derive(Clone, Copy)]
pub(super) struct Face {
    pub at: Vec2,
    pub right: Vec2,
    pub out: Vec2,
}

impl Face {
    /// The face on an edge of an outline, about its middle, and half its length.
    pub fn of(outline: &[[f32; 2]], edge: usize) -> (Face, f32) {
        let (a, b) = (
            Vec2::from(outline[edge]),
            Vec2::from(outline[(edge + 1) % outline.len()]),
        );
        let out = (b - a).normalize().perp() * -1.0;
        // Right, as seen from outside, is from `b` to `a`.
        (
            Face {
                at: (a + b) / 2.0,
                right: (a - b).normalize(),
                out,
            },
            a.distance(b) / 2.0,
        )
    }

    /// The point `along` the face, at a height above the floor, `proud` metres out from it.
    pub fn point(&self, along: f32, height: f32, proud: f32) -> Vec3 {
        let p = self.at + self.right * along + self.out * proud;
        Vec3::new(p.x, F + height, p.y)
    }

    pub fn along(&self, p: Vec2) -> f32 {
        (p - self.at).dot(self.right)
    }

    pub fn right3(&self) -> Vec3 {
        Vec3::new(self.right.x, 0.0, self.right.y)
    }

    pub fn out3(&self) -> Vec3 {
        Vec3::new(self.out.x, 0.0, self.out.y)
    }
}

/// An opening with a curved head: its middle, half its width, and the heights of its sill, of where the
/// curve starts and of how far the curve rises.
#[derive(Clone, Copy)]
pub(super) struct Arch {
    pub at: f32,
    pub half: f32,
    pub sill: f32,
    pub spring: f32,
    pub rise: f32,
}

impl Arch {
    /// The height of the head, `aside` from the middle.
    pub fn head(&self, aside: f32) -> f32 {
        self.spring + self.rise * (1.0 - (aside / self.half).powi(2)).max(0.0).sqrt()
    }

    /// Points along the curve from left to right, `wider` metres outside the opening.
    pub fn curve(&self, wider: f32, steps: usize) -> Vec<(f32, f32)> {
        (0..=steps)
            .map(|i| {
                let (s, c) = (std::f32::consts::PI * (1.0 - i as f32 / steps as f32)).sin_cos();
                (self.at + c * (self.half + wider), self.spring + s * (self.rise + wider))
            })
            .collect()
    }
}

/// A polygon moved outwards by `by` metres (inwards if negative), with its corners mitred.
pub(super) fn grown(outline: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let n = outline.len();
    (0..n)
        .map(|i| {
            let [a, b, c] = [outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]].map(Vec2::from);
            let out = |d: Vec2| -d.normalize().perp();
            let (first, second) = (out(b - a), out(c - b));
            let mitre = (first + second) / (1.0 + first.dot(second)).max(0.2);
            (b + mitre * by).into()
        })
        .collect()
}

impl Scene {
    pub(super) fn aud_flat_quad(&mut self, rgb: Rgb, corners: [Vec3; 4], normal: Vec3) {
        self.tinted(rgb, |batch| batch.quad(corners, normal));
    }

    /// A level sheet between an outline and a smaller one in it. Both must be seen whole from the middle of the hall.
    pub(super) fn aud_between(&mut self, rgb: Rgb, outer: &[[f32; 2]], inner: &[[f32; 2]], y: f32, up: bool) {
        let from = hall::C;
        let mut turns: Vec<f32> = outer
            .iter()
            .chain(inner)
            .map(|&p| (Vec2::from(p) - from).to_angle())
            .collect();
        turns.sort_by(f32::total_cmp);
        turns.push(turns[0] + std::f32::consts::TAU);
        let hit = |outline: &[[f32; 2]], turn: f32| {
            let way = Vec2::from_angle(turn);
            let far = (0..outline.len()).filter_map(|i| {
                let (a, b) = (
                    Vec2::from(outline[i]) - from,
                    Vec2::from(outline[(i + 1) % outline.len()]) - from,
                );
                let (along, across) = (b - a, way.perp_dot(b - a));
                if across.abs() < 1e-6 {
                    return None;
                }
                let (reach, part) = (a.perp_dot(along) / across, a.perp_dot(way) / across);
                ((-1e-4..=1.0001).contains(&part) && reach > 0.0).then_some(reach)
            });
            from + way * far.fold(0.0, f32::max)
        };
        for pair in turns.windows(2) {
            // Just inside of each corner, as an edge may run along the line of sight.
            let (a, b) = (pair[0] + 1e-5, pair[1] - 1e-5);
            if b - a < 1e-4 {
                continue;
            }
            let corners = [hit(inner, a), hit(outer, a), hit(outer, b), hit(inner, b)].map(|p| Vec3::new(p.x, y, p.y));
            self.aud_flat_quad(rgb, corners, if up { Vec3::Y } else { Vec3::NEG_Y });
        }
    }

    pub(super) fn aud_cuboid(&mut self, rgb: Rgb, middle: Vec3, along: Vec3, size: Vec3) {
        self.tinted(rgb, |batch| batch.block(middle, along, size));
    }

    /// A rectangle on a face, from `x0` to `x1` along it and between two heights.
    pub(super) fn aud_panel(&mut self, rgb: Rgb, face: &Face, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], proud: f32) {
        if x1 - x0 < 0.001 || y1 - y0 < 0.001 {
            return;
        }
        let corners = [
            face.point(x0, y0, proud),
            face.point(x1, y0, proud),
            face.point(x1, y1, proud),
            face.point(x0, y1, proud),
        ];
        self.aud_flat_quad(rgb, corners, face.out3());
    }

    /// A box on a face, standing `deep` out from `proud - deep`.
    pub(super) fn aud_slab(
        &mut self,
        rgb: Rgb,
        face: &Face,
        along: f32,
        height: f32,
        proud: f32,
        [wide, tall, deep]: [f32; 3],
    ) {
        self.aud_cuboid(
            rgb,
            face.point(along, height, proud - deep / 2.0),
            face.right3(),
            Vec3::new(wide, tall, deep),
        );
    }

    /// A wall with arched openings through it, `deep` metres thick at each.
    pub(super) fn aud_arched_wall(
        &mut self,
        rgb: Rgb,
        face: &Face,
        [from, to]: [f32; 2],
        [low, high]: [f32; 2],
        arches: &[Arch],
        deep: f32,
    ) {
        const STEPS: usize = 12;
        let mut x = from;
        for arch in arches {
            let (left, right) = (arch.at - arch.half, arch.at + arch.half);
            self.aud_panel(rgb, face, [x, left], [low, high], 0.0);
            self.aud_panel(rgb, face, [left, right], [low, arch.sill], 0.0);
            let curve = arch.curve(0.0, STEPS);
            for pair in curve.windows(2) {
                let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
                let above = [
                    face.point(x0, y0, 0.0),
                    face.point(x1, y1, 0.0),
                    face.point(x1, high, 0.0),
                    face.point(x0, high, 0.0),
                ];
                self.aud_flat_quad(rgb, above, face.out3());
                // The underside of the arch.
                let under = [
                    face.point(x0, y0, 0.0),
                    face.point(x1, y1, 0.0),
                    face.point(x1, y1, -deep),
                    face.point(x0, y0, -deep),
                ];
                let normal = (face.right3() * (arch.at - (x0 + x1) / 2.0) + Vec3::Y * (arch.spring - (y0 + y1) / 2.0))
                    .normalize_or(Vec3::NEG_Y);
                self.aud_flat_quad(SHADE, under, normal);
            }
            for (side, way) in [(left, 1.0), (right, -1.0)] {
                let jamb = [
                    face.point(side, arch.sill, 0.0),
                    face.point(side, arch.spring, 0.0),
                    face.point(side, arch.spring, -deep),
                    face.point(side, arch.sill, -deep),
                ];
                self.aud_flat_quad(SHADE, jamb, face.right3() * way);
            }
            let sill = [
                face.point(left, arch.sill, 0.0),
                face.point(right, arch.sill, 0.0),
                face.point(right, arch.sill, -deep),
                face.point(left, arch.sill, -deep),
            ];
            self.aud_flat_quad(SHADE, sill, Vec3::Y);
            x = right;
        }
        self.aud_panel(rgb, face, [x, to], [low, high], 0.0);
    }

    /// The joints between blocks of stone, about 1.2 by 0.6 m, that go round the arches and their surrounds.
    pub(super) fn aud_joints(&mut self, face: &Face, [from, to]: [f32; 2], [low, high]: [f32; 2], arches: &[Arch]) {
        const COURSE: f32 = 0.6;
        let courses = ((high - low) / COURSE).ceil() as usize;
        // Whether a height on an opening, or its surround, is taken.
        let taken = |arch: &Arch, y: f32| {
            let wide = arch.half + 0.24;
            let half = if y <= arch.spring {
                wide
            } else {
                wide * (1.0 - ((y - arch.spring) / (arch.rise + 0.24)).powi(2)).max(0.0).sqrt()
            };
            (y > arch.sill && half > 0.0).then_some([arch.at - half, arch.at + half])
        };
        for i in 0..courses {
            let y = low + COURSE * i as f32;
            let top = (y + COURSE).min(high);
            if i > 0 {
                let mut x = from;
                for [a, b] in arches.iter().filter_map(|arch| taken(arch, y)) {
                    self.aud_panel(JOINT, face, [x, a.max(x)], [y - 0.008, y + 0.008], 0.004);
                    x = b.max(x);
                }
                self.aud_panel(JOINT, face, [x, to], [y - 0.008, y + 0.008], 0.004);
            }
            let mut x = from + if i % 2 == 0 { 1.2 } else { 0.6 };
            while x < to {
                let clear = !arches.iter().any(|arch| {
                    [y, top]
                        .iter()
                        .any(|&y| taken(arch, y).is_some_and(|[a, b]| x > a && x < b))
                });
                if clear {
                    self.aud_panel(JOINT, face, [x - 0.007, x + 0.007], [y, top], 0.004);
                }
                x += 1.2;
            }
        }
    }

    /// The raised band of stone round the head of an arch.
    pub(super) fn aud_archivolt(&mut self, rgb: Rgb, face: &Face, arch: &Arch, wide: f32, proud: f32) {
        let (inner, outer) = (arch.curve(0.0, 12), arch.curve(wide, 12));
        for i in 0..12 {
            let at = |(x, y): (f32, f32), out: f32| face.point(x, y, out);
            self.aud_flat_quad(
                rgb,
                [
                    at(inner[i], proud),
                    at(inner[i + 1], proud),
                    at(outer[i + 1], proud),
                    at(outer[i], proud),
                ],
                face.out3(),
            );
            let normal =
                (face.right3() * (outer[i].0 - arch.at) + Vec3::Y * (outer[i].1 - arch.spring)).normalize_or(Vec3::Y);
            self.aud_flat_quad(
                rgb,
                [
                    at(outer[i], 0.0),
                    at(outer[i + 1], 0.0),
                    at(outer[i + 1], proud),
                    at(outer[i], proud),
                ],
                normal,
            );
        }
    }

    /// A flat sheet that fills an arched opening, set `back` into the wall.
    pub(super) fn aud_arch_fill(&mut self, rgb: Rgb, face: &Face, arch: &Arch, back: f32) {
        self.aud_panel(
            rgb,
            face,
            [arch.at - arch.half, arch.at + arch.half],
            [arch.sill, arch.spring],
            -back,
        );
        let curve = arch.curve(0.0, 12);
        for pair in curve.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| face.point(x, y, -back));
            let middle = face.point(arch.at, arch.spring, -back);
            self.tinted(rgb, |batch| batch.triangle([middle, a, b], face.out3()));
        }
    }

    /// Bars from the middle of an arch's foot to its curve, and a half ring between.
    pub(super) fn aud_fan_bars(&mut self, rgb: Rgb, face: &Face, arch: &Arch, back: f32, rays: usize, wide: f32) {
        let foot = face.point(arch.at, arch.spring, -back);
        for (x, y) in arch.curve(0.0, rays + 1).into_iter().skip(1).take(rays) {
            self.aud_bar(rgb, face, foot, face.point(x, y, -back), wide);
        }
        let inner = Arch {
            half: arch.half * 0.45,
            rise: arch.rise * 0.45,
            ..*arch
        }
        .curve(0.0, 8);
        for pair in inner.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| face.point(x, y, -back));
            self.aud_bar(rgb, face, a, b, wide);
        }
    }

    /// A thin square bar between two points on a face.
    pub(super) fn aud_bar(&mut self, rgb: Rgb, face: &Face, a: Vec3, b: Vec3, wide: f32) {
        let along = (b - a).normalize();
        let up = face.out3().cross(along).normalize();
        self.tinted(rgb, |batch| {
            batch.tilted_block((a + b) / 2.0, along, up, Vec3::new(a.distance(b), wide, wide))
        });
    }

    /// A ring of stone round the building, between two outlines grown from `outline`, skipping some edges.
    pub(super) fn aud_ring(
        &mut self,
        rgb: Rgb,
        outline: &[[f32; 2]],
        [outer, inner]: [f32; 2],
        [low, high]: [f32; 2],
        skip: &[usize],
    ) {
        let (a, b) = (grown(outline, outer), grown(outline, inner));
        let n = outline.len();
        for i in (0..n).filter(|i| !skip.contains(i)) {
            let j = (i + 1) % n;
            let at = |p: [f32; 2], y: f32| Vec3::new(p[0], F + y, p[1]);
            let out = Face::of(outline, i).0.out3();
            self.aud_flat_quad(rgb, [at(a[i], low), at(a[j], low), at(a[j], high), at(a[i], high)], out);
            self.aud_flat_quad(
                rgb,
                [at(b[i], low), at(b[j], low), at(b[j], high), at(b[i], high)],
                -out,
            );
            self.aud_flat_quad(
                rgb,
                [at(a[i], high), at(a[j], high), at(b[j], high), at(b[i], high)],
                Vec3::Y,
            );
            self.aud_flat_quad(
                rgb,
                [at(a[i], low), at(a[j], low), at(b[j], low), at(b[i], low)],
                Vec3::NEG_Y,
            );
            // Close the ends where the ring stops.
            for (end, next, way) in [(i, (i + n - 1) % n, 1.0), (j, j, -1.0)] {
                if skip.contains(&next) {
                    let normal = Face::of(outline, i).0.right3() * way;
                    self.aud_flat_quad(
                        rgb,
                        [at(a[end], low), at(b[end], low), at(b[end], high), at(a[end], high)],
                        normal,
                    );
                }
            }
        }
    }

    /// A Greek Doric column with no base: a fluted, tapering shaft, a round cushion and a square block.
    pub(super) fn aud_column(&mut self, at: Vec2, low: f32, high: f32, detail: bool) {
        let base = Vec3::new(at.x, F + low, at.y);
        let capital = 0.55;
        let shaft = high - low - capital;
        let sides = if detail { 40 } else { 8 };
        let around = |i: usize, radius: f32| {
            // Every other corner is the bottom of a flute.
            let deep = if detail && i % 2 == 1 { 0.93 } else { 1.0 };
            let angle = std::f32::consts::TAU * i as f32 / sides as f32;
            Vec3::new(angle.cos(), 0.0, angle.sin()) * radius * deep
        };
        for i in 0..sides {
            let [a, b] = [around(i, 0.6), around(i + 1, 0.6)];
            let [c, d] = [around(i + 1, 0.475), around(i, 0.475)];
            let up = Vec3::Y * shaft;
            let mut normal = (b - a).cross(up).normalize();
            if normal.dot(a + b) < 0.0 {
                normal = -normal;
            }
            self.aud_flat_quad(PALE, [base + a, base + b, base + up + c, base + up + d], normal);
        }
        let sides = if detail { 16 } else { 8 };
        let ring = |i: usize, radius: f32, y: f32| {
            let angle = std::f32::consts::TAU * i as f32 / sides as f32;
            base + Vec3::new(angle.cos() * radius, y, angle.sin() * radius)
        };
        for i in 0..sides {
            let quad = [
                ring(i, 0.48, shaft),
                ring(i + 1, 0.48, shaft),
                ring(i + 1, 0.68, shaft + 0.27),
                ring(i, 0.68, shaft + 0.27),
            ];
            let out = (quad[0] + quad[1]) / 2.0 - base - Vec3::Y * shaft;
            self.aud_flat_quad(PALE, quad, (out.normalize() + Vec3::NEG_Y * 0.4).normalize());
            self.aud_flat_quad(
                PALE,
                [
                    ring(i, 0.5, shaft - 0.14),
                    ring(i + 1, 0.5, shaft - 0.14),
                    ring(i + 1, 0.5, shaft - 0.1),
                    ring(i, 0.5, shaft - 0.1),
                ],
                out.normalize(),
            );
        }
        self.aud_cuboid(
            PALE,
            base + Vec3::Y * (shaft + 0.41),
            Vec3::X,
            Vec3::new(1.4, 0.28, 1.4),
        );
    }

    /// A black fluted post with one white acorn globe, standing on `base`.
    pub(super) fn aud_acorn_lamp(&mut self, base: Vec3) {
        for (y, tall, wide) in [
            (0.2, 0.4, 0.34),
            (0.55, 0.3, 0.22),
            (1.95, 2.5, 0.13),
            (3.25, 0.1, 0.26),
        ] {
            self.aud_cuboid(IRON, base + Vec3::Y * y, Vec3::X, Vec3::new(wide, tall, wide));
        }
        self.tinted(0xeeeee4, |batch| {
            batch.tuft(base + Vec3::Y * 3.55, Vec3::new(0.2, 0.3, 0.2))
        });
        self.aud_cuboid(IRON, base + Vec3::Y * 3.9, Vec3::X, Vec3::new(0.12, 0.12, 0.12));
    }

    /// A small black lantern on a bracket on a wall.
    pub(super) fn aud_wall_lantern(&mut self, face: &Face, along: f32, height: f32) {
        self.aud_slab(IRON, face, along, height - 0.05, 0.16, [0.06, 0.06, 0.16]);
        self.aud_slab(0xe8dcae, face, along, height + 0.18, 0.3, [0.2, 0.3, 0.2]);
        for (y, wide) in [(0.0, 0.2), (0.36, 0.28), (0.45, 0.1)] {
            self.aud_slab(IRON, face, along, height + y, 0.2 + wide / 2.0, [wide, 0.06, wide]);
        }
        for side in [-0.1, 0.1] {
            self.aud_slab(IRON, face, along + side, height + 0.18, 0.31, [0.025, 0.34, 0.025]);
        }
    }

    /// An iron railing: a run of panels, each with a cross in it, between two points at their feet.
    pub(super) fn aud_railing(&mut self, a: Vec3, b: Vec3) {
        let count = (a.distance(b) / 1.6).round().max(1.0) as usize;
        let step = (b - a) / count as f32;
        let level = step.with_y(0.0).normalize();
        let mut bar = |from: Vec3, to: Vec3, wide: f32| {
            let way = (to - from).normalize();
            let side = if way.y.abs() > 0.99 {
                level
            } else {
                way.cross(Vec3::Y).normalize().cross(way)
            };
            self.tinted(IRON, |batch| {
                batch.tilted_block(
                    (from + to) / 2.0,
                    way,
                    side.normalize(),
                    Vec3::new(from.distance(to), wide, wide),
                )
            });
        };
        for i in 0..count {
            let (from, to) = (a + step * i as f32, a + step * (i + 1) as f32);
            bar(from, from + Vec3::Y, 0.06);
            for y in [0.12, 1.0] {
                bar(from + Vec3::Y * y, to + Vec3::Y * y, 0.05);
            }
            bar(from + Vec3::Y * 0.12, to + Vec3::Y, 0.03);
            bar(from + Vec3::Y, to + Vec3::Y * 0.12, 0.03);
        }
        bar(b, b + Vec3::Y, 0.06);
    }
}
