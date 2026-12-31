//! The stones of a large cemetery, thousands of them, from a table of bytes: flat markers, slabs, upright stones, pedestals,
//! obelisks and small tomb houses. Nobody's name is on them.
//!
//! A stone takes 12 bytes: its place from the corner of the table along x and z in units of 2 cm, its length, width and height in
//! centimetres, each as a whole number of 16 bits with the lower byte first; then the direction of its long side on the map in
//! degrees; then its tone times 8 plus its kind. The trees follow, with 8 bytes each: place, radius of the crown and height, in decimetres.

use std::f32::consts::{FRAC_PI_4, PI, SQRT_2};

use glam::{Vec2, Vec3, vec2, vec3};

use super::{
    house,
    kit::wound,
    outdoors,
    runs::Dice,
    shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{city::Scene, map};

/// How many bytes a stone and a tree take.
pub const STONE: usize = 12;
pub const TREE: usize = 8;

/// White, light grey, grey, dark, tan and red.
const TONES: [[u32; 3]; 6] = [
    [0xdad8cf, 0xcfcdc3, 0xe2e0d8],
    [0xb3b5b3, 0xa8aaa8, 0xbcbcb6],
    [0x8d9091, 0x838688, 0x989a98],
    [0x4d5053, 0x45474b, 0x5a5b5c],
    [0xb8a688, 0xa99777, 0xc4b498],
    [0x8c594b, 0x7d4e43, 0x9a6858],
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Marker,
    Slab,
    Upright,
    Pedestal,
    Obelisk,
    House,
}

#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub at: Vec2,
    /// The way of its long side.
    pub along: Vec2,
    pub long: f32,
    pub wide: f32,
    pub high: f32,
    pub kind: Kind,
    tone: usize,
}

const fn number(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// The first `count` stones of a table.
pub fn stones(bytes: &'static [u8], corner: Vec2, count: usize) -> impl Iterator<Item = Stone> {
    bytes.chunks_exact(STONE).take(count).map(move |b| {
        let n = |i: usize| f32::from(number(b, i * 2));
        let kind = [
            Kind::Marker,
            Kind::Slab,
            Kind::Upright,
            Kind::Pedestal,
            Kind::Obelisk,
            Kind::House,
        ][usize::from(b[11] % 8)];
        Stone {
            at: corner + vec2(n(0), n(1)) * 0.02,
            along: Vec2::from_angle(f32::from(b[10]).to_radians()),
            long: n(2) / 100.0,
            wide: n(3) / 100.0,
            high: n(4) / 100.0,
            kind,
            tone: usize::from(b[11] / 8),
        }
    })
}

impl Stone {
    pub fn plan(&self) -> Vec<[f32; 2]> {
        let (a, b) = (self.along * self.long / 2.0, self.along.perp() * self.wide / 2.0);
        wound([a + b, b - a, -a - b, a - b].map(|p| (self.at + p).into()).to_vec())
    }

    /// The lowest and the middle ground under it.
    fn ground(&self) -> [f32; 2] {
        let low = self
            .plan()
            .into_iter()
            .map(|p| map::ground(p.into()))
            .fold(f32::MAX, f32::min);
        [low - 0.06, map::ground(self.at)]
    }

    pub fn draw(&self, s: &mut Scene) {
        let mut dice = Dice((self.at.x * 50.0) as i32 as u32 ^ ((self.at.y * 50.0) as i32 as u32).rotate_left(16));
        let mut pick = |n: usize| (dice.roll() * n as f32) as usize % n;
        let ink = C(TONES[self.tone.min(5)][pick(3)]);
        let ([low, y], top) = (self.ground(), self.ground()[1] + self.high);
        let along = vec3(self.along.x, 0.0, self.along.y);
        let layer = |s: &mut Scene, share: [f32; 2], less: f32, [a, b]: [f32; 2]| {
            let size = [(self.long - less) * share[0], (self.wide - less) * share[1]].map(|n| n.max(0.05));
            block(
                s,
                ink,
                vec3(self.at.x, (a + b) / 2.0, self.at.y),
                along,
                vec3(size[0], b - a, size[1]),
            );
        };
        match self.kind {
            Kind::Marker => layer(s, [1.0; 2], 0.0, [low, top]),
            Kind::Slab if self.high < 0.3 => layer(s, [1.0; 2], 0.0, [low, top]),
            Kind::Slab => {
                layer(s, [1.0; 2], 0.12, [low, top - 0.12]);
                layer(s, [1.0; 2], 0.0, [top - 0.12, top]);
            }
            Kind::Upright => {
                let foot = y + (self.high * 0.25).min(0.2);
                layer(s, [1.0; 2], 0.0, [low, foot]);
                let (half, thick) = (self.long * 0.44, (self.wide * 0.55).clamp(0.09, 0.3));
                let shape = pick(3);
                let tall = top - foot;
                let rise = if shape == 0 { 0.0 } else { (tall * 0.25).min(half * 0.5) };
                let mut edge = vec![[-half, foot], [half, foot], [half, top - rise]];
                if shape == 1 {
                    edge.extend((1..6).map(|i| {
                        let a = PI * i as f32 / 6.0;
                        [half * a.cos(), top - rise + rise * a.sin()]
                    }));
                } else if shape == 2 {
                    edge.push([0.0, top]);
                }
                edge.push([-half, top - rise]);
                let out = self.along.perp();
                let face = Face::new(vec3(self.at.x, 0.0, self.at.y), vec3(out.x, 0.0, out.y));
                prism(s, ink, face, &edge, [-thick / 2.0, thick / 2.0]);
                poly(
                    s,
                    ink,
                    Face::new(vec3(self.at.x, 0.0, self.at.y), vec3(-out.x, 0.0, -out.y)),
                    &edge,
                    thick / 2.0,
                );
            }
            Kind::Pedestal => {
                let h = self.high;
                layer(s, [1.0; 2], 0.0, [low, y + h * 0.12]);
                layer(s, [0.84; 2], 0.0, [y + h * 0.12, y + h * 0.24]);
                layer(s, [0.66; 2], 0.0, [y + h * 0.24, y + h * 0.76]);
                layer(s, [0.8; 2], 0.0, [y + h * 0.76, y + h * 0.84]);
                let r = self.long.min(self.wide) * 0.3;
                let at = [self.at.x, self.at.y];
                match pick(3) {
                    0 => layer(s, [0.6; 2], 0.0, [y + h * 0.84, top]),
                    1 => lathe(
                        s,
                        ink,
                        at,
                        &[
                            (y + h * 0.84, r * 0.7),
                            (y + h * 0.88, r * 0.4),
                            (y + h * 0.95, r),
                            (top - 0.02, r * 0.8),
                            (top, 0.0),
                        ],
                        10,
                        0.0,
                    ),
                    _ => drum(
                        s,
                        ink,
                        at,
                        (y + h * 0.84, r * 1.3),
                        (top, 0.02),
                        4,
                        FRAC_PI_4 + self.along.to_angle(),
                    ),
                }
            }
            Kind::Obelisk => {
                let h = self.high;
                let r = self.long.min(self.wide) / 2.0 * SQRT_2;
                let (at, turn) = ([self.at.x, self.at.y], FRAC_PI_4 + self.along.to_angle());
                layer(s, [1.0; 2], 0.0, [low, y + h * 0.05]);
                layer(s, [0.8; 2], 0.0, [y + h * 0.05, y + h * 0.1]);
                layer(s, [0.62; 2], 0.0, [y + h * 0.1, y + h * 0.27]);
                layer(s, [0.7; 2], 0.0, [y + h * 0.27, y + h * 0.3]);
                drum(s, ink, at, (y + h * 0.3, r * 0.46), (y + h * 0.93, r * 0.3), 4, turn);
                drum(s, ink, at, (y + h * 0.93, r * 0.3), (top, 0.01), 4, turn);
            }
            Kind::House if self.high < 1.3 => {
                layer(s, [1.0; 2], 0.16, [low, top - 0.16]);
                layer(s, [1.0; 2], 0.0, [top - 0.16, top]);
            }
            Kind::House => self.house(s, ink, low, top),
        }
    }

    /// A small house for a family: its gables at the ends of its long side, the door in the lower one.
    fn house(&self, s: &mut Scene, ink: Ink, low: f32, top: f32) {
        let end = |way: f32| self.at + self.along * way * (self.long / 2.0 + 0.6);
        let front = if map::ground(end(1.0)) < map::ground(end(-1.0)) {
            self.along
        } else {
            -self.along
        };
        let site = house::Site(super::kit::Frame {
            origin: self.at + front * self.long / 2.0,
            u: -front.perp(),
            v: -front,
        });
        let (half, long) = (self.wide / 2.0, self.long);
        let eaves = top - (self.high * 0.25).min(0.6);
        site.cuboid(s, ink, [0.1 - half, half - 0.1], [low, eaves + 0.02], [0.1, long - 0.1]);
        site.gable(s, [ink; 3], [-half, 0.0, half, long], true, [eaves, top], 0.1);
        site.run(
            s,
            ink,
            &[[-half + 0.1, 0.1], [half - 0.1, 0.1]],
            [0.0, 0.07],
            [eaves - 0.16, eaves + 0.02],
        );
        let y = map::ground(self.at);
        let f = site.facing(0.1);
        let tall = (eaves - y - 0.3).min(1.95);
        for side in [-1.0, 1.0] {
            slab(
                s,
                ink,
                f,
                [side * 0.52 - 0.09, side * 0.52 + 0.09],
                [y, y + tall + 0.1],
                [-0.02, 0.08],
            );
            slab(
                s,
                C(0x4a4438),
                f,
                [side * 0.21 - 0.2, side * 0.21 + 0.2],
                [y + 0.1, y + tall],
                [-0.02, 0.025],
            );
            slab(
                s,
                C(0x2d2b26),
                f,
                [side * 0.21 - 0.12, side * 0.21 + 0.12],
                [y + tall * 0.45, y + tall - 0.15],
                [0.0, 0.035],
            );
        }
        slab(s, ink, f, [-0.7, 0.7], [y + tall + 0.1, y + tall + 0.24], [-0.02, 0.1]);
        site.cuboid(s, ink, [-0.7, 0.7], [y - 0.3, y + 0.1], [-0.3, 0.12]);
    }
}

/// A shrub, wider than high or not.
pub fn bush(s: &mut Scene, at: Vec2, half: [f32; 2], leaf: crate::city::Mat) {
    s.mat(leaf)
        .tuft(outdoors::up(at, half[1] * 0.9), Vec3::new(half[0], half[1], half[0]));
}

/// A wall over a round arch between two posts, as thick as from one distance to the other, in so many parts. It has no top face.
pub fn arch(
    s: &mut Scene,
    ink: Ink,
    f: Face,
    [a, b]: [f32; 2],
    [spring, crown, top]: [f32; 3],
    [near, far]: [f32; 2],
    parts: usize,
) {
    let (middle, half) = ((a + b) / 2.0, (b - a) / 2.0);
    let edge = |i: usize| {
        let t = PI * (1.0 - i as f32 / parts as f32);
        [middle + half * t.cos(), spring + (crown - spring) * t.sin()]
    };
    for i in 0..parts {
        let ([u0, y0], [u1, y1]) = (edge(i), edge(i + 1));
        quad(
            s,
            ink,
            [f.p(u0, y0, far), f.p(u1, y1, far), f.p(u1, top, far), f.p(u0, top, far)],
            f.out,
        );
        quad(
            s,
            ink,
            [
                f.p(u0, y0, near),
                f.p(u1, y1, near),
                f.p(u1, top, near),
                f.p(u0, top, near),
            ],
            -f.out,
        );
        let slope = f.right * (y1 - y0) - Vec3::Y * (u1 - u0);
        quad(
            s,
            ink,
            [f.p(u0, y0, near), f.p(u1, y1, near), f.p(u1, y1, far), f.p(u0, y0, far)],
            slope.normalize(),
        );
    }
}

/// A fence of black iron, over the ground or a floor: places `[u, y, v]` of its foot.
pub fn iron(s: &mut Scene, site: &house::Site, line: &[[f32; 3]]) {
    const IRON: Ink = C(0x1f2122);
    for (seg_idx, w) in line.windows(2).enumerate() {
        let [a, b] = [w[0], w[1]].map(|[u, y, v]| site.p3(u, y, v));
        let dz = (seg_idx % 2) as f32 * 0.0006;
        for y in [0.12, 0.78, 0.95] {
            beam(s, IRON, a + Vec3::Y * y, b + Vec3::Y * y, [0.035 + dz, 0.035 + dz]);
        }
        let count = ((a.distance(b) / 0.13).round() as usize).max(1);
        let flat = (b - a).with_y(0.0).normalize();
        let start = usize::from(seg_idx > 0);
        for i in start..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            let (wide, high) = if i == 0 || i == count {
                (0.06, 1.08)
            } else {
                (0.018, 0.95)
            };
            block(s, IRON, p + Vec3::Y * high / 2.0, flat, vec3(wide, high, wide));
        }
    }
}

/// The pieces of a low wall whose top is level for some metres and then steps with the ground: their ends, and how deep and high
/// each goes. The top is `top` over the higher ground beside it.
fn levels(a: Vec2, b: Vec2, thick: f32, top: f32) -> Vec<([Vec2; 2], f32, f32)> {
    let flat = (b - a).normalize();
    let side = flat.perp() * (thick / 2.0 + 0.1);
    let drop = (map::ground(a) - map::ground(b)).abs();
    let most = (a.distance(b) * 0.15 / drop.max(0.01)).clamp(0.6, 2.6);
    let piece = |(a, b): (Vec2, Vec2)| {
        let around = [a + side, a - side, b + side, b - side].map(map::ground);
        let (low, high) = around
            .into_iter()
            .fold((f32::MAX, f32::MIN), |(low, high), y| (low.min(y), high.max(y)));
        ([a, b], low, high + top)
    };
    outdoors::pieces(&[a, b], most).into_iter().map(piece).collect()
}

/// A low wall under a coping, in level pieces.
pub fn level_wall(s: &mut Scene, [face, coping]: [Ink; 2], a: Vec2, b: Vec2, thick: f32, top: f32) {
    let flat = (b - a).normalize();
    let along = vec3(flat.x, 0.0, flat.y);
    for (seg_idx, ([a, b], low, y)) in levels(a, b, thick, top).into_iter().enumerate() {
        let (middle, long) = ((a + b) / 2.0, a.distance(b));
        let hash = ((middle.x * 7.0).round() as i32)
            .wrapping_mul(17)
            .wrapping_add((middle.y * 11.0).round() as i32)
            .wrapping_add(seg_idx as i32 * 3);
        let dz = ((seg_idx % 2) * 3 + (hash.unsigned_abs() as usize % 3)) as f32 * 0.0004;
        block(
            s,
            face,
            vec3(middle.x, (low - 0.1 + y - 0.068) / 2.0, middle.y),
            along,
            vec3(long, y - 0.068 - low + 0.1, thick + dz),
        );
        block(
            s,
            coping,
            vec3(middle.x, y - 0.035 + dz, middle.y),
            along,
            vec3(long + 0.02, 0.07, thick + 0.08 + dz),
        );
    }
}

pub fn beam(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, [wide, tall]: [f32; 2]) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X) * wide / 2.0;
    let up = side.cross(along).normalize() * tall / 2.0;
    let around = [side + up, side - up, -side - up, up - side];
    for i in 0..4 {
        let (p, q) = (around[i], around[(i + 1) % 4]);
        sheet3(s, paint, &[a + p, b + p, b + q, a + q], a + (p + q) * 1000.0);
    }
    for (end, way) in [(a, -1.0), (b, 1.0)] {
        sheet3(s, paint, &around.map(|c| end + c), end + along * way * 1000.0);
    }
}
