// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! Two decks connected by stairs with two open chutes and a tube slide.
use super::shapes::Ink::{C, M};
use super::{
    kit::{Frame, Model},
    outdoors::{self, post_plan},
    shapes::*,
};
use crate::{city::*, map};
const HIGH: f32 = 2.4;
const LOW: f32 = 1.25;
const HATCH: f32 = 2.55;
const FOOT: f32 = 3.15;
const TUBE: [[f32; 3]; 8] = [
    [0., 1.1, 2.91],
    [-0.55, 1.8, 2.78],
    [-1.08, 2.5, 2.27],
    [-1.22, 3.2, 1.8],
    [-1.14, 4.0, 1.27],
    [-0.78, 4.7, 0.91],
    [-0.25, 5.12, 0.76],
    [0.32, 5.42, 0.74],
];
// Open chutes. Each pair is a center in the rotated frame.
const LONG: [[f32; 2]; 5] = [
    [-0.32, -1.18],
    [-0.32, -1.65],
    [-0.53, -2.65],
    [-1.3, -4.12],
    [-1.62, -4.8],
];
const SHORT: [[f32; 2]; 4] = [[5.2, 0.1], [5.2, 0.52], [5.95, 2.1], [6.26, 2.75]];

struct PlayFrame(Frame);
impl PlayFrame {
    fn at(&self, [x, z]: [f32; 2]) -> Vec2 {
        self.0.at(x, z)
    }
    fn base(&self) -> f32 {
        map::ground(self.0.origin)
    }
    fn axis(&self) -> Vec3 {
        Vec3::new(self.0.u.x, 0., self.0.u.y)
    }
    fn point(&self, x: f32, z: f32, h: f32) -> Vec3 {
        let p = self.0.at(x, z);
        Vec3::new(p.x, self.base() + h, p.y)
    }

    fn chute(&self, m: &mut Model, line: &[[f32; 2]], high: f32) {
        let low = map::ground(self.at(*line.last().unwrap())) + 0.12;
        let levels = [
            self.base() + high,
            self.base() + high - 0.08,
            low + 0.11,
            low,
        ];
        for (i, pair) in line.windows(2).enumerate() {
            let (a, b) = (self.at(pair[0]), self.at(pair[1]));
            let (dir, last) = ((b - a).normalize(), i + 2 == line.len());
            let (start, end) = if line.len() == 5 {
                let ys = [
                    levels[0],
                    levels[1],
                    self.base() + 1.42,
                    levels[2],
                    levels[3],
                ];
                (ys[i], ys[i + 1])
            } else {
                (levels[i], levels[i + 1])
            };
            // Lap the bends so that a step along the inner edge stays on the chute.
            let extra = if last { 0. } else { 0.14 };
            let finish = b + dir * extra;
            let height = end + (end - start) * extra / a.distance(b);
            m.ramp(
                a,
                finish,
                1.06,
                start,
                height,
                0.07,
                Mat::Yellow,
                Mat::Yellow,
            );
            for side in [-1., 1.] {
                let d = dir.perp() * side * 0.53;
                m.ramp(
                    a + d,
                    finish + d,
                    0.075,
                    start + 0.16,
                    height + 0.16,
                    0.22,
                    Mat::Yellow,
                    Mat::Yellow,
                );
                m.edge(a + d, finish + d, 0.075, end - 0.2, start + 0.3);
            }
        }
    }

    fn guard(&self, m: &mut Model, a: Vec2, b: Vec2, lo: f32, hi: f32) {
        m.edge(a, b, 0.07, lo.min(hi) - 0.1, lo.max(hi) + 1.0);

        // The wall keeps feet off these narrow sloping rails.
        m.ramp(a, b, 0.065, lo + 0.7, hi + 0.7, 0.64, Mat::Navy, Mat::Navy);
        m.ramp(a, b, 0.07, lo + 1., hi + 1., 0.1, Mat::Maroon, Mat::Maroon);
        let n = (a.distance(b) / 0.24).ceil() as usize;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            let y = lo + (hi - lo) * f;
            m.show(
                Mat::Steel,
                post_plan(a.lerp(b, f), 0.018),
                y + 0.69,
                y + 0.94,
            );
        }
    }

    fn model(&self) -> Model {
        let mut m = Model::default();
        let (high, low) = (self.base() + HIGH, self.base() + LOW);
        for (bounds, y) in [
            ([-1.2, -1.2, 1.2, 1.2], high),
            ([1.92, -0.62, 4.0, 0.62], low),
            ([4., -2.15, 6.12, 0.12], low),
            ([4., 0.12, 4.65, 0.62], low),
        ] {
            m.floor(self.0.rect(bounds), y, 0.14, Mat::PaintGrey, Mat::Charcoal);
        }
        // The upper flight begins on the landing, above the short flight from the mulch.
        let foot = self.0.at(HATCH, FOOT);
        let bottom = map::ground(foot) + 0.06;
        outdoors::steps_open(
            &mut m,
            foot,
            self.0.at(HATCH, 0.62),
            1.24,
            [bottom, low],
            Mat::Charcoal,
        );
        outdoors::steps_open(
            &mut m,
            self.0.at(1.92, 0.),
            self.0.at(1.2, 0.),
            1.24,
            [low, high],
            Mat::Charcoal,
        );
        for side in [-0.62, 0.62] {
            self.guard(
                &mut m,
                self.0.at(HATCH + side, FOOT),
                self.0.at(HATCH + side, 0.62),
                bottom,
                low,
            );
            self.guard(
                &mut m,
                self.0.at(1.2, side),
                self.0.at(1.92, side),
                high,
                low,
            );
        }
        for (a, b) in [
            ([-1.2, -1.2], [-1.2, 1.2]),
            ([-1.2, 1.2], [-0.54, 1.2]),
            ([0.54, 1.2], [1.2, 1.2]),
            ([-1.2, -1.2], [-0.86, -1.2]),
            ([0.22, -1.2], [1.2, -1.2]),
            ([1.2, -1.2], [1.2, -0.62]),
            ([1.2, 0.62], [1.2, 1.2]),
        ] {
            self.guard(&mut m, self.at(a), self.at(b), high, high);
        }
        for (a, b) in [
            ([1.92, -0.62], [4., -0.62]),
            ([3.17, 0.62], [4., 0.62]),
            ([4., 0.62], [4.65, 0.62]),
            ([4.65, 0.62], [4.65, 0.12]),
            ([4., -0.62], [4., -2.15]),
            ([4., -2.15], [6.12, -2.15]),
            ([6.12, -2.15], [6.12, 0.12]),
            ([5.74, 0.12], [6.12, 0.12]),
        ] {
            self.guard(&mut m, self.at(a), self.at(b), low, low);
        }
        m.edge(
            self.0.at(-0.54, 1.2),
            self.0.at(0.54, 1.2),
            0.06,
            high,
            high + 1.1,
        );
        self.chute(&mut m, &LONG, HIGH);
        self.chute(&mut m, &SHORT, LOW);
        m
    }

    fn tube(&self, s: &mut Scene) {
        let path = TUBE.map(|[x, z, h]| self.point(x, z, h));
        let ring = |i: usize, j: usize| {
            let tangent =
                (path[(i + 1).min(path.len() - 1)] - path[i.saturating_sub(1)]).normalize();
            let side = tangent.cross(Vec3::Y).normalize();
            let angle = std::f32::consts::TAU * j as f32 / 12.;
            path[i] + (side * angle.cos() + side.cross(tangent) * angle.sin()) * 0.51
        };
        ink(s, C(0xb52f32), |batch| {
            for i in 0..path.len() - 1 {
                for j in 0..12 {
                    if i == path.len() - 2 && j < 6 {
                        continue;
                    }
                    let (a, b, c, d) = (
                        ring(i, j),
                        ring(i, j + 1),
                        ring(i + 1, j + 1),
                        ring(i + 1, j),
                    );
                    let normal =
                        ((a + b + c + d) * 0.25 - (path[i] + path[i + 1]) * 0.5).normalize();
                    batch.quad([a, b, c, d], normal);
                    batch.quad([d, c, b, a], -normal);
                }
            }
        });
    }

    fn draw(&self, s: &mut Scene) {
        self.model().draw(s);
        for (x, z, span, eave) in [(0., 0., 1.12, 4.32), (5.06, -1.02, 0.98, 3.23)] {
            for dx in [-span, span] {
                for dz in [-span, span] {
                    let p = self.0.at(x + dx, z + dz);
                    lathe(
                        s,
                        M(Mat::Charcoal),
                        p.into(),
                        &[(map::ground(p) - 0.05, 0.067), (self.base() + eave, 0.067)],
                        8,
                        0.,
                    );
                }
            }
            s.mat(Mat::Metal)
                .cone(self.point(x, z, eave), span * 1.48, 0.6);
        }
        self.tube(s);
        for i in [3, 6] {
            let [x, z, h] = TUBE[i];
            let at = self.0.at(x, z);
            lathe(
                s,
                M(Mat::Charcoal),
                at.into(),
                &[
                    (map::ground(at) - 0.05, 0.048),
                    (self.base() + h - 0.46, 0.048),
                ],
                8,
                0.,
            );
        }
        // Curved access ladder at the lower platform.
        let rung = |i: usize| {
            let angle = i as f32 * std::f32::consts::FRAC_PI_2 / 7.;
            self.point(6.12 + 1.97 * angle.sin(), -0.87, LOW * angle.cos())
        };
        for i in 0..7 {
            let (a, b) = (rung(i), rung(i + 1));
            s.mat(Mat::Steel)
                .block(a, self.axis(), Vec3::new(0.045, 0.04, 0.52));
            for side in [-0.26, 0.26] {
                let shift = self.axis().cross(Vec3::Y) * side;
                let dir = (b - a).normalize();
                s.mat(Mat::Charcoal).tilted_block(
                    (a + b) * 0.5 + shift,
                    dir,
                    self.axis().cross(Vec3::Y),
                    Vec3::new(a.distance(b) + 0.01, 0.05, 0.05),
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene, site: Frame) {
    s.place("play-frame", "furniture/playground/two-deck", |s| {
        PlayFrame(site).draw(s)
    });
}
