//! A building of a brick plant: four walls, of brick below and of ribbed steel above, under a roof that is the same all along one way.

use super::*;

/// The sides: along the least `v`, the greatest `v`, the least `u` and the greatest `u`.
pub const FRONT: usize = 0;
pub const BACK: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
const THICK: f32 = 0.25;

pub struct Shed {
    /// Which of `SITES` its places are in.
    pub site: usize,
    pub r: [f32; 4],
    /// Whether the ridge runs along `u`.
    pub along: bool,
    /// The roof across the ridge: place and height, in order.
    pub roof: &'static [[f32; 2]],
    /// Where its walls start, how high the brick goes, and whether one can walk in.
    pub foot: f32,
    pub brick: f32,
    pub open: bool,
    /// How far the roof comes past the walls.
    pub eaves: f32,
    /// Which sides have a wall of its own.
    pub walls: [bool; 4],
    /// Openings: the side, from and to along it, and the heights.
    pub holes: &'static [(usize, [f32; 2], [f32; 2])],
    /// Shut doors and windows on the walls.
    pub marks: &'static [(usize, [f32; 2], [f32; 2], Ink)],
    pub inks: Inks,
}

/// Brick, two shades of steel, and two of the roof.
#[derive(Clone, Copy)]
pub struct Inks {
    pub brick: Ink,
    pub steel: [Ink; 2],
    pub roof: [Ink; 2],
}

/// A shed to change what differs from.
pub const PLAIN: Shed = Shed {
    site: 0,
    r: [0.0; 4],
    along: true,
    roof: &[],
    foot: -3.2,
    brick: -9.0,
    open: false,
    eaves: 0.35,
    walls: [true; 4],
    holes: &[],
    marks: &[],
    inks: RED,
};
pub const RED: Inks = Inks {
    brick: BRICK,
    steel: [C(0xb9b6ab), C(0xaaa79c)],
    roof: [C(0x8c4a47), C(0x7f423f)],
};
pub const RUST: Inks = Inks {
    roof: [C(0xa88478), C(0x99766b)],
    ..RED
};
pub const WHITE: Inks = Inks {
    roof: [C(0xdedacd), C(0xcfcabc)],
    ..RED
};
pub const TAUPE: Inks = Inks {
    brick: BRICK,
    steel: [C(0xa39a89), C(0x958c7c)],
    roof: [C(0x968b7c), C(0x897e70)],
};
pub const DARK: Inks = Inks {
    steel: [C(0x7c4240), C(0x6f3a38)],
    ..RED
};

impl Shed {
    pub fn site(&self) -> &'static Site {
        &SITES[self.site]
    }

    /// The height of the roof at a place across the ridge.
    pub fn over(&self, t: f32) -> f32 {
        let last = self.roof.len() - 1;
        let i = (1..last).find(|&i| t < self.roof[i][0]).unwrap_or(last);
        let ([a, h], [b, k]) = (self.roof[i - 1], self.roof[i]);
        h + (k - h) * ((t - a) / (b - a)).clamp(0.0, 1.0)
    }
    pub fn ridge(&self) -> f32 {
        self.roof.iter().map(|p| p[1]).fold(f32::MIN, f32::max)
    }
    /// From and to along a side.
    fn long(&self, side: usize) -> [f32; 2] {
        let [u0, v0, u1, v1] = self.r;
        if side < 2 { [u0, u1] } else { [v0, v1] }
    }
    /// A place on a side, `d` in from its face.
    fn on(&self, side: usize, t: f32, y: f32, d: f32) -> Vec3 {
        let [u0, v0, u1, v1] = self.r;
        // A little outside the edge of the floor, which would shine through it.
        let d = d - 0.02;
        let [u, v] = [[t, v0 + d], [t, v1 - d], [u0 + d, t], [u1 - d, t]][side];
        self.site().p3(u, y, v)
    }
    fn top(&self, side: usize, t: f32) -> f32 {
        match (self.along, side) {
            (true, FRONT) | (false, LEFT) => self.roof[0][1],
            (true, BACK) | (false, RIGHT) => self.roof[self.roof.len() - 1][1],
            _ => self.over(t),
        }
    }

    /// The parts of a side between its openings: from and to along it, and from which height up to which, or to the roof.
    fn pieces(&self, side: usize, most: f32) -> Vec<([f32; 2], f32, Option<f32>)> {
        let [a, b] = self.long(side);
        let mut cuts = vec![a, b];
        cuts.extend(self.holes.iter().filter(|h| h.0 == side).flat_map(|h| h.1));
        if self.along == (side >= 2) {
            cuts.extend(self.roof.iter().map(|p| p[0]));
        }
        cuts.retain(|&t| (a..=b).contains(&t));
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|x, y| (*x - *y).abs() < 0.01);
        let mut all = Vec::new();
        for pair in cuts.windows(2) {
            let mut here: Vec<_> = self
                .holes
                .iter()
                .filter(|h| h.0 == side && h.1[0] < (pair[0] + pair[1]) / 2.0 && h.1[1] > (pair[0] + pair[1]) / 2.0)
                .map(|h| h.2)
                .collect();
            here.sort_by(|p, q| p[0].total_cmp(&q[0]));
            let count = ((pair[1] - pair[0]) / most).ceil().max(1.0) as usize;
            for i in 0..count {
                let t = [i, i + 1].map(|k| pair[0] + (pair[1] - pair[0]) * k as f32 / count as f32);
                let mut low = self.foot;
                for h in &here {
                    if h[0] > low + 0.01 {
                        all.push((t, low, Some(h[0])));
                    }
                    low = h[1];
                }
                all.push((t, low, None));
            }
        }
        all
    }

    /// The openings that start at a floor: from, to and that height.
    pub fn sills(&self) -> impl Iterator<Item = (Vec2, Vec2, f32)> {
        self.holes
            .iter()
            .filter(|h| [LOW, THIRD, YARD].contains(&h.2[0]))
            .map(|&(side, [a, b], [low, _])| {
                let [p, q] = [a, b].map(|t| self.on(side, t, 0.0, 0.0));
                (vec2(p.x, p.z), vec2(q.x, q.z), low)
            })
    }

    pub fn draw(&self, s: &mut Scene) {
        for side in (0..4).filter(|&k| self.walls[k]) {
            let [a, b] = self.long(side);
            let middle = self.on(side, (a + b) / 2.0, 0.0, 0.0);
            let out = (middle - self.on(side, (a + b) / 2.0, 0.0, 1.0)).normalize() * 1e4;
            for (i, ([a, b], low, high)) in self.pieces(side, 1.25).into_iter().enumerate() {
                let tops = high.map_or([self.top(side, a), self.top(side, b)], |y| [y, y]);
                let mut part = |low: f32, tops: [f32; 2], ink: Ink, inner: Ink| {
                    let face = |d: f32| {
                        [
                            self.on(side, a, low, d),
                            self.on(side, b, low, d),
                            self.on(side, b, tops[1], d),
                            self.on(side, a, tops[0], d),
                        ]
                    };
                    sheet3(s, ink, &face(0.0), middle + out);
                    if self.open {
                        sheet3(s, inner, &face(THICK), middle - out);
                    }
                };
                let split = self.brick.min(tops[0]).min(tops[1]);
                if split > low {
                    part(low, [split, split], self.inks.brick, OLD);
                }
                if tops[0].max(tops[1]) > split.max(low) + 0.001 {
                    part(split.max(low), tops, self.inks.steel[i % 2], SHEET);
                }
            }
            // The insides of the openings.
            for &(_, [a, b], [low, high]) in self.holes.iter().filter(|h| h.0 == side) {
                let edge = |t: f32, y: f32| [self.on(side, t, y, 0.0), self.on(side, t, y, THICK)];
                let long = self.long(side);
                for (t, way) in [(a, 1.0), (b, -1.0)] {
                    // Beside another opening there is only what is higher than that.
                    let beside = self
                        .holes
                        .iter()
                        .filter(|h| h.0 == side && h.1.iter().any(|&o| (o - t).abs() < 0.01) && h.1 != [a, b])
                        .map(|h| h.2[1])
                        .fold(low, f32::max);
                    let low = beside;
                    if t > long[0] + 0.01 && t < long[1] - 0.01 && low < high {
                        let ([p, q], [r, w]) = (edge(t, low), edge(t, high));
                        let toward = self.on(side, t + way, low, 0.0) - self.on(side, t, low, 0.0);
                        sheet3(s, TRIM, &[p, q, w, r], p + toward * 1e4);
                    }
                }
                let ([p, q], [r, w]) = (edge(a, high), edge(b, high));
                sheet3(s, TRIM, &[p, q, w, r], p - Vec3::Y * 1e4);
            }
            for &(_, [a, b], [low, high], ink) in self.marks.iter().filter(|m| m.0 == side) {
                for (grow, d, ink) in [(0.1, -0.03, TRIM), (0.0, -0.05, ink)] {
                    let face = [
                        self.on(side, a - grow, low, d),
                        self.on(side, b + grow, low, d),
                        self.on(side, b + grow, high + grow, d),
                        self.on(side, a - grow, high + grow, d),
                    ];
                    sheet3(s, ink, &face, middle + out);
                }
            }
        }
        self.cover(s);
        if self.open {
            self.frames(s);
        }
    }

    /// The roof, in strips along the ridge, a little past the walls.
    fn cover(&self, s: &mut Scene) {
        let site = self.site();
        let [near, far, left, right] = [0, 1, 2, 3].map(|k| {
            // Nobody walks into an edge that is as low as a head.
            let [from, to] = self.long(k);
            let low = [from, to]
                .map(|t| self.top(k, t) - map::ground(self.on(k, t, 0.0, -0.5).xz()))
                .into_iter()
                .fold(f32::MAX, f32::min);
            if !self.walls[k] {
                0.0
            } else if low < 2.1 {
                self.eaves.min(0.05)
            } else {
                self.eaves
            }
        });
        let [u0, v0, u1, v1] = self.r;
        let ([a, b], ends) = if self.along {
            ([u0 - left, u1 + right], [near, far])
        } else {
            ([v0 - near, v1 + far], [left, right])
        };
        let place = |t: f32, y: f32, w: f32| if self.along { site.p3(w, y, t) } else { site.p3(t, y, w) };
        let mut line: Vec<[f32; 2]> = self.roof.to_vec();
        let last = line.len() - 1;
        for (i, j, by) in [(0, 1, -ends[0]), (last, last - 1, ends[1])] {
            let slope = (line[i][1] - line[j][1]) / (line[i][0] - line[j][0]);
            line[i] = [line[i][0] + by, line[i][1] + slope * by];
        }
        let count = ((b - a) / 1.6).ceil() as usize;
        for pair in line.windows(2) {
            let ([t0, y0], [t1, y1]) = (pair[0], pair[1]);
            for i in 0..count {
                let w = [i, i + 1].map(|k| a + (b - a) * k as f32 / count as f32);
                let sheet = |up: f32| {
                    [
                        place(t0, y0 + up, w[0]),
                        place(t1, y1 + up, w[0]),
                        place(t1, y1 + up, w[1]),
                        place(t0, y0 + up, w[1]),
                    ]
                };
                sheet3(s, self.inks.roof[i % 2], &sheet(0.08), place(t0, y0 + 1e4, a));
            }
            let sheet = [
                place(t0, y0 + 0.02, a),
                place(t1, y1 + 0.02, a),
                place(t1, y1 + 0.02, b),
                place(t0, y0 + 0.02, b),
            ];
            sheet3(s, UNDER, &sheet, place(t0, y0 - 1e4, a));
        }
        // The edge all round, so that the roof is not thin air from the side.
        for w in [a, b] {
            for pair in line.windows(2) {
                beam(
                    s,
                    TRIM,
                    place(pair[0][0], pair[0][1] + 0.03, w),
                    place(pair[1][0], pair[1][1] + 0.03, w),
                    [0.06, 0.14],
                );
            }
        }
        for (k, [t, y]) in [line[0], line[last]].into_iter().enumerate() {
            if ends[k] > 0.0 {
                beam(s, TRIM, place(t, y + 0.03, a), place(t, y + 0.03, b), [0.06, 0.14]);
            }
        }
    }

    /// The steel under the roof.
    fn frames(&self, s: &mut Scene) {
        let site = self.site();
        let [u0, v0, u1, v1] = self.r;
        let [a, b] = if self.along { [u0, u1] } else { [v0, v1] };
        let place = |t: f32, y: f32, w: f32| if self.along { site.p3(w, y, t) } else { site.p3(t, y, w) };
        let count = ((b - a) / 9.0).round().max(1.0) as usize;
        for i in 0..count {
            let w = a + (b - a) * (i as f32 + 0.5) / count as f32;
            for pair in self.roof.windows(2) {
                let ([t0, y0], [t1, y1]) = (pair[0], pair[1]);
                beam(s, STEEL, place(t0, y0 - 0.3, w), place(t1, y1 - 0.3, w), [0.16, 0.45]);
            }
        }
        for pair in self.roof.windows(2) {
            let ([t0, y0], [t1, y1]) = (pair[0], pair[1]);
            let rows = ((t1 - t0) / 3.0).round().max(1.0);
            for i in 0..rows as usize {
                let f = (i as f32 + 0.5) / rows;
                let (t, y) = (t0 + (t1 - t0) * f, y0 + (y1 - y0) * f);
                beam(s, STEEL, place(t, y - 0.06, a), place(t, y - 0.06, b), [0.08, 0.14]);
            }
        }
    }

    pub fn plan(&self) -> Vec<[f32; 2]> {
        area(self.site(), self.r)
    }
}
