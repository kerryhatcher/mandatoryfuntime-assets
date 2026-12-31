//! Fire stations: a `Park` for the grounds and the houses on them, and the tall doors of the bays where the engines stand.
//!
//! A bay whose inside somebody has seen has an `Open` hole in the wall of its house at the same place, and a room behind it.

use std::f32::consts::PI;

use glam::Vec2;

use super::{
    home::{Home, On},
    house::leaf,
    kit::Model,
    park::Park,
    shapes::{
        Face,
        Ink::{self, C, M},
        arch, band, bar, poly, sheet3, slab,
    },
};
use crate::city::{Mat, Scene};

#[derive(Clone, Copy, PartialEq)]
pub enum Roll {
    /// Rolled up under the ceiling: one walks in below it.
    Up,
    /// Down, with the bay behind it.
    Down,
    /// Down, on a wall with nothing known behind it.
    Shut,
}

/// The heights of a `Patch` of ground from its file, made by `tools/station_ground.py`.
pub const fn heights<const N: usize>(bytes: &[u8]) -> [i16; N] {
    assert!(bytes.len() == N * 2);
    let (mut all, mut i) = ([0; N], 0);
    while i < N {
        all[i] = i16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
        i += 1;
    }
    all
}

/// A door of wide sections that rolls up on rails.
pub struct Bay {
    pub on: On,
    /// Its middle along the wall, in the frame of the house, half its width, and its height.
    pub at: f32,
    pub half: f32,
    pub high: f32,
    pub door: Roll,
    pub ink: Ink,
    /// How many sections it has, and which of them have glass, counted from the ground.
    pub rows: usize,
    pub glass: &'static [usize],
    /// How high the fan of glass over it is, or 0 where the head is straight.
    pub fan: f32,
}

pub struct Station {
    pub park: Park,
    pub home: &'static Home,
    pub bays: &'static [Bay],
    /// Closed doors of the crew's rooms, as seen in the bay: the way that each looks, and its place along the wall.
    pub inner: &'static [(On, f32)],
    /// Drains with grates in the floor of the bay.
    pub drains: &'static [[f32; 4]],
    /// Smooth bands round the tops of the walls, in front of flat roofs.
    pub bands: &'static [Band],
}

/// A band that stands out a little from the walls and goes up past the roof behind it. `line` is where the walls are, in the frame of the house: with the
/// house on its left, seen from above with the street at the foot, so from left to right along the front. It is a ring if it ends where it begins.
pub struct Band {
    pub line: &'static [[f32; 2]],
    /// Its foot and its top above the floor.
    pub y: [f32; 2],
    pub ink: Ink,
}

impl Band {
    /// How far it stands out, and how thick it is behind that.
    const OUT: f32 = 0.12;
    const THICK: f32 = 0.3;

    /// The line moved out by so much, with its corners kept sharp.
    fn moved(&self, out: f32) -> Vec<Vec2> {
        let line: Vec<Vec2> = self.line.iter().map(|&p| p.into()).collect();
        let (last, ring) = (line.len() - 1, self.line.first() == self.line.last());
        let away = |i: usize| -(line[i + 1] - line[i]).normalize().perp();
        (0..=last)
            .map(|i| {
                let before = if i > 0 {
                    away(i - 1)
                } else if ring {
                    away(last - 1)
                } else {
                    away(0)
                };
                let after = if i < last {
                    away(i)
                } else if ring {
                    away(0)
                } else {
                    before
                };
                line[i] + (before + after) / (1.0 + before.dot(after)) * out
            })
            .collect()
    }

    fn draw(&self, s: &mut Scene, home: &Home) {
        let (site, [low, high]) = (home.site(), self.y.map(|y| home.floor + y));
        let (outer, inner) = (self.moved(Self::OUT), self.moved(Self::OUT - Self::THICK));
        for i in 1..outer.len() {
            let [a, b, c, d] = [outer[i - 1], outer[i], inner[i], inner[i - 1]];
            let middle = (a + b + c + d) / 4.0;
            let within = site.p3(middle.x, (low + high) / 2.0, middle.y);
            // Each side is seen from where it points to, away from the middle of the band.
            for (p, q) in [(a, b), (d, c)] {
                let corners = [
                    site.p3(p.x, low, p.y),
                    site.p3(q.x, low, q.y),
                    site.p3(q.x, high, q.y),
                    site.p3(p.x, high, p.y),
                ];
                let side = (corners[0] + corners[2]) / 2.0;
                sheet3(s, self.ink, &corners, side + (side - within) * 100.0);
            }
            for (y, up) in [(low, -1.0), (high, 1.0)] {
                sheet3(
                    s,
                    self.ink,
                    &[a, b, c, d].map(|p| site.p3(p.x, y, p.y)),
                    site.p3(middle.x, y, middle.y) + glam::Vec3::Y * up * 100.0,
                );
            }
        }
        if outer.len() >= 2 {
            let last = outer.len() - 1;
            for (end, next) in [(0, 1), (last, last - 1)] {
                let (o, inn) = (outer[end], inner[end]);
                let mid_end = (o + inn) * 0.5;
                let mid_next = (outer[next] + inner[next]) * 0.5;
                let away = (mid_end - mid_next).normalize_or_zero();
                let corners = [
                    site.p3(o.x, low, o.y),
                    site.p3(inn.x, low, inn.y),
                    site.p3(inn.x, high, inn.y),
                    site.p3(o.x, high, o.y),
                ];
                let center = site.p3(mid_end.x, (low + high) * 0.5, mid_end.y);
                sheet3(
                    s,
                    self.ink,
                    &corners,
                    center + glam::Vec3::new(away.x, 0.0, away.y) * 100.0,
                );
            }
        }
    }
}

impl Bay {
    fn place(&self, home: &Home) -> (Face, f32) {
        let (f, flip) = home.face(self.on);
        (f, self.at * flip)
    }

    fn draw(&self, s: &mut Scene, home: &Home) {
        let ((f, u), y, (half, high)) = (self.place(home), home.floor, (self.half, self.high));
        let (trim, dark) = (home.coat.trim, C(0x2f3233));
        for [a, b] in [[u - half - 0.1, u - half], [u + half, u + half + 0.1]] {
            slab(s, trim, f, [a, b], [y, y + high + 0.1], [0.0, 0.034]);
        }
        slab(
            s,
            trim,
            f,
            [u - half, u + half],
            [y + high, y + high + 0.1],
            [0.0, 0.034],
        );
        if self.fan > 0.0 {
            let (low, wide) = (y + high + 0.1, half + 0.1);
            let line = |more: f32| arch(u, wide + more - 0.12, low, self.fan + more - 0.12, 8);
            poly(s, M(Mat::Glass), f, &line(0.0), 0.012);
            band(s, trim, f, &line(0.0), &line(0.24), [0.0, 0.05]);
            for turn in [0.6_f32, 1.1, PI / 2.0, PI - 1.1, PI - 0.6] {
                bar(
                    s,
                    self.ink,
                    f,
                    [u, low],
                    [
                        u + (wide - 0.12) * turn.cos() * 0.98,
                        low + (self.fan - 0.12) * turn.sin() * 0.98,
                    ],
                    0.05,
                    [0.014, 0.03],
                );
            }
        }
        let [near, far] = if self.door == Roll::Shut {
            [0.0, 0.026]
        } else {
            [-0.27, -0.22]
        };
        if self.door != Roll::Shut {
            for [a, b] in [[u - half - 0.07, u - half - 0.02], [u + half + 0.02, u + half + 0.07]] {
                slab(s, M(Mat::Metal), f, [a, b], [y, y + high + 0.16], [-0.26, -0.2]);
            }
        }
        if self.door == Roll::Up {
            // It lies on its rails under the ceiling.
            slab(
                s,
                self.ink,
                f,
                [u - half, u + half],
                [y + high + 0.12, y + high + 0.17],
                [-0.45 - high, -0.45],
            );
            for k in 1..self.rows {
                let d = -0.45 - high * k as f32 / self.rows as f32;
                slab(
                    s,
                    dark,
                    f,
                    [u - half, u + half],
                    [y + high + 0.115, y + high + 0.16],
                    [d - 0.012, d + 0.012],
                );
            }
            return;
        }
        let tall = high / self.rows as f32;
        slab(s, self.ink, f, [u - half, u + half], [y + 0.01, y + high], [near, far]);
        for k in 0..self.rows {
            let low = y + tall * k as f32;
            if k > 0 {
                slab(
                    s,
                    dark,
                    f,
                    [u - half, u + half],
                    [low - 0.01, low + 0.01],
                    [near - 0.003, far + 0.003],
                );
            }
            if self.glass.contains(&k) {
                let (count, wide) = (4, half * 2.0 / 4.0);
                for i in 0..count {
                    let a = u - half + wide * i as f32;
                    slab(
                        s,
                        M(Mat::Glass),
                        f,
                        [a + 0.07, a + wide - 0.07],
                        [low + 0.1, low + tall - 0.1],
                        [near - 0.006, far + 0.006],
                    );
                }
            }
        }
    }

    fn build(&self, m: &mut Model, home: &Home) {
        if self.door == Roll::Down {
            let (f, u) = self.place(home);
            let at = |u: f32| {
                let p = f.p(u, 0.0, -0.22);
                Vec2::new(p.x, p.z)
            };
            m.edge(
                at(u - self.half),
                at(u + self.half),
                0.12,
                home.floor - 0.1,
                home.floor + self.high,
            );
        }
    }
}

impl Station {
    pub fn model(&self) -> Model {
        let mut m = self.park.model();
        self.bays.iter().for_each(|b| b.build(&mut m, self.home));
        m
    }

    pub(in crate::city) fn draw(&self, s: &mut Scene) {
        let (home, y) = (self.home, self.home.floor);
        self.bays.iter().for_each(|b| b.draw(s, home));
        for &(on, at) in self.inner {
            let (f, flip) = home.face(on);
            let u = at * flip;
            slab(s, home.coat.trim, f, [u - 0.58, u + 0.58], [y, y + 2.22], [0.0, 0.05]);
            leaf(s, f, [u, 0.48], [y, y + 2.1], [home.coat.door, home.coat.door]);
        }
        self.bands.iter().for_each(|band| band.draw(s, home));
        for &[u0, v0, u1, v1] in self.drains {
            home.site()
                .cuboid(s, C(0x35383a), [u0, u1], [y - 0.01, y + 0.005], [v0, v1]);
        }
    }
}

/// The `DETAIL` of a parcel with a `STATION`: a place in its house.
#[macro_export]
macro_rules! station_detail {
    ($at:expr) => {
        static MODEL: std::sync::LazyLock<$crate::city::world::kit::Model> =
            std::sync::LazyLock::new(|| STATION.model());
        static MODELS: std::sync::LazyLock<Vec<$crate::city::world::kit::Model>> =
            std::sync::LazyLock::new(|| STATION.park.models());
        static DETAIL: Detail = Detail {
            at: $at,
            open_ground: false,
            cellars: || STATION.park.homes.iter().flat_map(|h| h.cellars()).collect(),
            doors: || STATION.park.homes.iter().flat_map(|h| h.doors()).collect(),
            tops: || STATION.park.homes.iter().flat_map(|h| h.tops()).collect(),
            contents: |s| {
                STATION.park.draw(s, &MODEL, &MODELS);
                STATION.draw(s);
            },
            ground: |s, tile| STATION.park.ground(s, tile),
        };
    };
}
