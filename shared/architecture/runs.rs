//! The walls of a floor plan, one straight run at a time. Each has a face on either side with its own colour and covering,
//! and doors, windows and sliding panels in it. A house lists its runs, and gets from them what is drawn and what is felt.
//! Floors may be at any height, so each opening gives its own foot and top.

use glam::{Vec2, Vec3};

use super::{
    facade::{Gap, brickwork},
    kit::Model,
    parcel::Door,
    shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::city::{Mat, Scene};

/// How one side of a wall looks: its colour, that of its boards and frames, what it is made of, and the height of the floor
/// at its foot. Without a floor it is an outer side, which goes down to the foot of the wall.
#[derive(Clone, Copy)]
pub struct Side {
    pub wall: Ink,
    pub trim: Ink,
    pub kind: Kind,
    pub floor: Option<f32>,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Plain,
    /// Upright boards.
    Boards,
    /// Flat stones laid dry, in these colours.
    Stone([Ink; 4]),
}

/// How a leaf hangs: what it is called, what it is made of, the panes in its upper half, whether it opens to the back of
/// the wall, whether its hinge is at the left as seen from the front, and whether it stands open at first.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub id: &'static str,
    pub label: &'static str,
    pub mat: Mat,
    pub panes: usize,
    pub back: bool,
    pub left: bool,
    pub open: bool,
}

#[derive(Clone, Copy)]
pub enum Fill {
    /// Nothing in it, so that one can walk through.
    Open,
    Door(Leaf),
    /// Two leaves that meet: this one at the left, and the name of the other.
    Pair(Leaf, &'static str),
    /// Fixed panes side by side.
    Glass(usize),
    /// Panes with blinds behind them.
    Blinds(usize),
    /// Sliding panels that stay shut.
    Shut(usize),
}

/// An opening: from and to in metres from the left end of the wall's front, its foot and its top.
#[derive(Clone, Copy)]
pub struct Hole {
    pub at: [f32; 2],
    pub y: [f32; 2],
    pub fill: Fill,
}

/// A wall from `a` to `b` on the map, the left and the right end of its front. `thick` is that of its front layer and of its
/// back one.
pub struct Run {
    pub a: Vec2,
    pub b: Vec2,
    pub sides: [Side; 2],
    pub thick: [f32; 2],
    pub foot: f32,
    pub high: f32,
    /// The line of its top where that is not level: places along the front and heights, from left to right.
    pub crown: Vec<[f32; 2]>,
    /// The parts of what is over `high` that are glass, from and to.
    pub lights: Vec<[f32; 2]>,
    /// How high the footing shows on an outer side, and its colour.
    pub base: Option<(f32, Ink)>,
    pub holes: Vec<Hole>,
}

/// How wide the frame of a window is.
const FRAME: f32 = 0.055;

impl Run {
    pub fn length(&self) -> f32 {
        self.a.distance(self.b)
    }

    /// Its front, with `u` from `a`.
    pub fn front(&self) -> Face {
        let d = (self.b - self.a).normalize();
        Face::new(Vec3::new(self.a.x, 0.0, self.a.y), Vec3::new(-d.y, 0.0, d.x))
    }

    pub fn back(&self) -> Face {
        let f = self.front();
        Face::new(f.p(self.length(), 0.0, -self.deep()), -f.out)
    }

    fn deep(&self) -> f32 {
        self.thick[0] + self.thick[1]
    }

    fn gap(h: &Hole) -> Gap {
        Gap::new((h.at[0] + h.at[1]) / 2.0, (h.at[1] - h.at[0]) / 2.0, h.y, 0.0)
    }

    fn is_way(h: &Hole) -> bool {
        matches!(h.fill, Fill::Door(_) | Fill::Pair(..) | Fill::Open)
    }

    /// How high it is at a place along its front.
    fn top(&self, u: f32) -> f32 {
        let at = self.crown.windows(2).find(|w| u <= w[1][0]);
        at.map_or(self.high, |w| {
            w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
        })
    }

    pub fn doors(&self) -> Vec<Door> {
        let f = self.front();
        let flat = |v: Vec3| Vec2::new(v.x, v.z);
        let mut doors = Vec::new();
        for h in &self.holes {
            let [p, q] = h.at;
            let mut hang = |leaf: Leaf, left: bool, id: &'static str, width: f32| {
                let d = if leaf.back { 0.03 - self.deep() } else { -0.03 };
                doors.push(Door {
                    id,
                    label: leaf.label,
                    hinge: f.p(if left { p + 0.05 } else { q - 0.05 }, h.y[0], d),
                    along: flat(f.right) * if left { 1.0 } else { -1.0 },
                    into: flat(f.out) * if leaf.back { -1.0 } else { 1.0 },
                    width,
                    height: h.y[1] - h.y[0] - 0.05,
                    mat: leaf.mat,
                    panes: leaf.panes,
                    open: leaf.open,
                });
            };
            match h.fill {
                Fill::Door(leaf) => hang(leaf, leaf.left, leaf.id, q - p - 0.1),
                Fill::Pair(leaf, other) => {
                    let width = (q - p - 0.1) / 2.0 - 0.005;
                    hang(leaf, true, leaf.id, width);
                    hang(leaf, false, other, width);
                }
                _ => {}
            }
        }
        doors
    }

    pub fn build(&self, m: &mut Model) {
        let pair = self.holes.iter().any(|h| matches!(h.fill, Fill::Pair(..)));
        for door in self.doors() {
            m.stops(&door, !pair);
        }
    }

    /// Whether it is a wall between inside and outside.
    pub fn outer(&self) -> bool {
        self.sides.iter().any(|side| side.floor.is_none())
    }

    pub fn draw(&self, s: &mut Scene) {
        self.paint(s, |s, _, draw| draw(s));
    }

    /// As `draw`, with the sides that look into rooms apart from the outside. What is in the wall itself is outside, if one side is.
    pub fn draw_apart(&self, s: &mut Scene) {
        self.paint(s, |s, inside, draw| if inside { () } else { draw(s) });
    }

    /// Draws it piece by piece. `put` gets whether a piece is inside, and draws it.
    fn paint(&self, s: &mut Scene, put: impl Fn(&mut Scene, bool, &mut dyn FnMut(&mut Scene))) {
        let (front, back, long) = (self.front(), self.back(), self.length());
        // An opening goes down to just under the floor, so that no top of a wall lies in its plane.
        let through: Vec<_> = self
            .holes
            .iter()
            .map(|h| {
                let g = Self::gap(h);
                Gap {
                    foot: if Self::is_way(h) || matches!(h.fill, Fill::Shut(_)) {
                        g.foot - 0.027
                    } else {
                        g.foot
                    },
                    ..g
                }
            })
            .collect();
        let turned: Vec<_> = through.iter().map(|g| Gap { u: long - g.u, ..*g }).collect();
        let hash = ((self.a.x * 13.0).round() as i32)
            .wrapping_mul(31)
            .wrapping_add(((self.a.y * 7.0).round() as i32).wrapping_mul(17))
            .wrapping_add(((self.b.x * 19.0).round() as i32).wrapping_mul(23))
            .wrapping_add(((self.b.y * 11.0).round() as i32).wrapping_mul(13))
            .wrapping_add((self.foot * 37.0).round() as i32)
            .wrapping_add((self.high * 29.0).round() as i32);
        let run_dz = (hash.unsigned_abs() % 29) as f32 * 0.00015;
        // Both sides are a little shorter, so that their ends don't lie in the face of the next wall.
        for (i, (f, gaps, ends)) in [
            (front.moved(0.0, 0.0, -run_dz), &through, [0.007, long - 0.007]),
            (back.moved(0.0, 0.0, -run_dz), &turned, [0.012, long - 0.012]),
        ]
        .into_iter()
        .enumerate()
        {
            let side = self.sides[i];
            let low = side.floor.map_or(self.foot, |y| y - 0.05).max(self.foot);
            put(s, side.floor.is_some(), &mut |s| {
                brickwork(s, side.wall, f, ends, [low, self.high], self.thick[i], gaps);
                self.gable(s, i, f, ends);
                self.dress(s, i, f, gaps, low, run_dz);
            });
        }
        put(s, !self.outer(), &mut |s| {
            for h in &self.holes {
                let inks = self.sides.map(|l| l.trim);
                match h.fill {
                    Fill::Glass(cols) => self.window(s, h.at, h.y, cols, inks, false),
                    Fill::Blinds(cols) => self.window(s, h.at, h.y, cols, inks, true),
                    Fill::Shut(count) => self.panels(s, h, count),
                    _ => {}
                }
            }
        });
    }

    /// What is over `high`, for one of its sides.
    fn gable(&self, s: &mut Scene, i: usize, f: Face, ends: [f32; 2]) {
        if self.crown.is_empty() {
            return;
        }
        let long = self.length();
        let turn = |u: f32| if i == 0 { u } else { long - u };
        let top = |u: f32| self.top(turn(u)).max(self.high);
        let mut lights: Vec<_> = self
            .lights
            .iter()
            .map(|&[a, b]| {
                let (a, b) = (turn(a), turn(b));
                [a.min(b), a.max(b)]
            })
            .collect();
        lights.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let peaks: Vec<f32> = self.crown.iter().map(|p| turn(p[0])).collect();
        let mut cuts: Vec<f32> = ends
            .into_iter()
            .chain(peaks)
            .chain(lights.iter().flatten().copied())
            .map(|u| u.clamp(ends[0], ends[1]))
            .collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        for (w_idx, w) in cuts.windows(2).enumerate() {
            let middle = (w[0] + w[1]) / 2.0;
            let glass = lights.iter().any(|l| middle > l[0] && middle < l[1]);
            let (a, b) = (top(w[0]), top(w[1]));
            let foot = if glass {
                [a - 0.12, b - 0.12]
            } else {
                [self.high - 0.001, self.high - 0.001]
            };
            if a - foot[0] > 0.01 || b - foot[1] > 0.01 {
                let dz = 0.0003 + (w_idx % 5) as f32 * 0.0002;
                prism(
                    s,
                    self.sides[i].wall,
                    f,
                    &[[w[0], foot[0]], [w[1], foot[1]], [w[1], b], [w[0], a]],
                    [-self.thick[i] - dz, -dz],
                );
            }
            if glass && i == 0 {
                let d = -self.deep() / 2.0;
                let inks = self.sides.map(|l| l.trim);
                prism(
                    s,
                    M(Mat::ClearGlass),
                    f,
                    &[[w[0], self.high], [w[1], self.high], [w[1], foot[1]], [w[0], foot[0]]],
                    [d - 0.004, d + 0.004],
                );
                member(
                    s,
                    f,
                    [w[0] + 0.004, w[1] - 0.004],
                    [self.high - 0.05, self.high + 0.03],
                    d,
                    0.045,
                    inks,
                );
            }
        }
        if i == 0 {
            self.bars(s, f, &lights);
        }
    }

    /// The upright bars of the glass over `high`, and one level bar where it is tall.
    fn bars(&self, s: &mut Scene, f: Face, lights: &[[f32; 2]]) {
        let (d, inks) = (-self.deep() / 2.0, self.sides.map(|l| l.trim));
        for &[a, b] in lights {
            let count = ((b - a) / 1.15).round().max(1.0) as usize;
            let places: Vec<f32> = (0..=count)
                .map(|j| (a + (b - a) * j as f32 / count as f32).clamp(a + 0.03, b - 0.03))
                .collect();
            for &u in &places {
                member(
                    s,
                    f,
                    [u - 0.03, u + 0.03],
                    [self.high + 0.028, self.top(u) - 0.13],
                    d,
                    0.04,
                    inks,
                );
            }
            for w in places.windows(2) {
                let y = self.high + 0.55;
                if self.top(w[0]).min(self.top(w[1])) > y + 0.45 {
                    member(s, f, [w[0] + 0.028, w[1] - 0.028], [y - 0.03, y + 0.03], d, 0.036, inks);
                }
            }
        }
    }

    /// What covers a side: boards or stones, a frame round each opening, a skirting along the floor, or the footing.
    fn dress(&self, s: &mut Scene, i: usize, f: Face, gaps: &[Gap], low: f32, run_dz: f32) {
        let (Side { trim, kind, floor, .. }, long) = (self.sides[i], self.length());
        let turn = |u: f32| if i == 0 { u } else { long - u };
        let clear = |y: [f32; 2]| {
            spans(
                [0.012, long - 0.012],
                gaps.iter()
                    .filter(|g| g.foot - 0.05 < y[1] && g.spring + 0.05 > y[0])
                    .map(|g| [g.u - g.half - 0.08, g.u + g.half + 0.08]),
            )
        };
        for g in gaps {
            for u in [
                [g.u - g.half - 0.07, g.u - g.half - 0.004],
                [g.u + g.half + 0.004, g.u + g.half + 0.07],
            ] {
                slab(s, trim, f, u, [g.foot.max(low + 0.052), g.spring], [-0.01, 0.022]);
            }
            slab(
                s,
                trim,
                f,
                [g.u - g.half - 0.07, g.u + g.half + 0.07],
                [g.spring + 0.004, g.spring + 0.07],
                [-0.01, 0.026],
            );
        }
        for (h, g) in self.holes.iter().zip(gaps).filter(|(h, _)| !Self::is_way(h)) {
            if !matches!(h.fill, Fill::Shut(_)) {
                slab(
                    s,
                    trim,
                    f,
                    [g.u - g.half - 0.09, g.u + g.half + 0.09],
                    [g.foot - 0.05, g.foot - 0.004],
                    [-0.01, 0.045],
                );
            }
        }
        match kind {
            Kind::Plain => {}
            Kind::Boards => {
                let line = darker(self.sides[i].wall);
                for k in 1..(long / 0.2) as usize {
                    let u = k as f32 * 0.2;
                    let top = self.top(turn(u)).max(self.high) - 0.01;
                    for [a, b] in spans(
                        [low + 0.05, top],
                        gaps.iter()
                            .filter(|g| (u - g.u).abs() < g.half + 0.09)
                            .map(|g| [g.foot - 0.06, g.spring + 0.08]),
                    ) {
                        slab(s, line, f, [u - 0.006, u + 0.006], [a, b], [-0.01, 0.003]);
                    }
                }
            }
            Kind::Stone(inks) => {
                let mut dice = Dice((f.at.x * 31.0 + f.at.z * 17.0).abs() as u32 + 5);
                let mut y = low;
                while y < self.high - 0.03 {
                    let next = (y + 0.06 + 0.09 * dice.roll()).min(self.high);
                    for [a, b] in clear([y, next]) {
                        let mut u = a;
                        while u < b - 0.01 {
                            let end = if b - u < 0.3 {
                                b
                            } else {
                                (u + 0.18 + 0.5 * dice.roll()).min(b)
                            };
                            let ink = inks[(dice.roll() * 4.0) as usize % 4];
                            slab(
                                s,
                                ink,
                                f,
                                [u + 0.004, end - 0.004],
                                [y + 0.004, next - 0.004],
                                [-0.01, 0.012 + 0.006 * (dice.roll() * 4.0).floor()],
                            );
                            u = end;
                        }
                    }
                    y = next;
                }
            }
        }
        match (floor, self.base) {
            (Some(y), _) if !matches!(kind, Kind::Stone(_)) => {
                for [a, b] in spans(
                    [0.012, long - 0.012],
                    gaps.iter()
                        .filter(|g| g.foot < y + 0.13)
                        .map(|g| [g.u - g.half - 0.07, g.u + g.half + 0.07]),
                ) {
                    slab(s, trim, f, [a, b], [y + run_dz, y + 0.11 + run_dz], [-0.01, 0.016]);
                }
            }
            (None, Some((top, ink))) if !matches!(kind, Kind::Stone(_)) => {
                for [a, b] in spans(
                    [0.012, long - 0.012],
                    gaps.iter()
                        .filter(|g| g.foot < top)
                        .map(|g| [g.u - g.half - 0.07, g.u + g.half + 0.07]),
                ) {
                    slab(
                        s,
                        ink,
                        f,
                        [a, b],
                        [low - 0.003 - run_dz, top - 0.0006 - run_dz],
                        [-0.01, 0.0176],
                    );
                }
            }
            _ => {}
        }
    }

    fn window(
        &self,
        s: &mut Scene,
        [a, b]: [f32; 2],
        [low, high]: [f32; 2],
        cols: usize,
        inks: [Ink; 2],
        blinds: bool,
    ) {
        let (f, d) = (self.front(), -self.deep() / 2.0);
        slab(
            s,
            M(Mat::ClearGlass),
            f,
            [a + 0.02, b - 0.02],
            [low + 0.02, high - 0.02],
            [d - 0.005, d + 0.005],
        );
        for y in [[low, low + FRAME], [high - FRAME, high]] {
            member(s, f, [a, b], y, d, 0.04, inks);
        }
        for i in 0..=cols {
            let u = (a + (b - a) * i as f32 / cols as f32).clamp(a + FRAME / 2.0 + 0.0006, b - FRAME / 2.0 - 0.0006);
            member(
                s,
                f,
                [u - FRAME / 2.0, u + FRAME / 2.0],
                [low + FRAME - 0.002, high - FRAME + 0.002],
                d,
                0.036,
                inks,
            );
        }
        if blinds {
            let count = ((high - low - 0.12) / 0.07) as usize;
            for i in 0..count {
                let y = low + FRAME + 0.02 + 0.07 * i as f32;
                slab(
                    s,
                    C(0xcfcabf),
                    f,
                    [a + FRAME + 0.002, b - FRAME - 0.002],
                    [y, y + 0.012],
                    [d - 0.034, d - 0.012],
                );
            }
        }
    }

    fn panels(&self, s: &mut Scene, h: &Hole, count: usize) {
        let (f, [a, b]) = (self.front(), h.at);
        let wide = (b - a) / count as f32;
        for i in 0..count {
            let d = -0.02 - 0.03 * (i % 2) as f32;
            let u = [a + wide * i as f32 - 0.01, a + wide * (i + 1) as f32 + 0.01].map(|u| u.clamp(a, b));
            slab(s, self.sides[0].wall, f, u, h.y, [d - 0.025, d]);
            // The cup that a finger goes in.
            let cup = if i % 2 == 0 { u[1] - 0.12 } else { u[0] + 0.12 };
            slab(
                s,
                M(Mat::Metal),
                f,
                [cup - 0.025, cup + 0.025],
                [h.y[0] + 0.92, h.y[0] + 1.0],
                [d - 0.01, d + 0.004],
            );
        }
        slab(
            s,
            self.sides[1].wall,
            f,
            [a, b],
            h.y,
            [-self.deep(), 0.02 - self.deep()],
        );
    }
}

fn front_of(f: Face, d: f32) -> Face {
    f.moved(0.0, 0.0, d)
}

/// The same plane seen from the other side. Its own `u` is `-u`.
fn behind(f: Face, d: f32) -> Face {
    Face::new(f.p(0.0, 0.0, d), -f.out)
}

/// What is left of a line when some stretches are taken out.
pub fn spans([a, b]: [f32; 2], taken: impl Iterator<Item = [f32; 2]>) -> Vec<[f32; 2]> {
    let mut taken: Vec<_> = taken.collect();
    taken.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut from = a;
    let mut left = Vec::new();
    for [p, q] in taken.into_iter().chain([[b, b]]) {
        if p.min(b) - from > 0.01 {
            left.push([from, p.min(b)]);
        }
        from = from.max(q);
    }
    left
}

pub fn darker(ink: Ink) -> Ink {
    match ink {
        C(rgb) => C([16, 8, 0]
            .into_iter()
            .fold(0, |sum, shift| sum | (((rgb >> shift & 0xff) * 3 / 5) << shift))),
        other => other,
    }
}

/// A member of a frame, with its own colour on each side.
pub fn member(s: &mut Scene, f: Face, u: [f32; 2], y: [f32; 2], d: f32, half: f32, inks: [Ink; 2]) {
    slab(s, inks[0], f, u, y, [d, d + half]);
    let du = ((u[1] - u[0]) * 0.02).min(0.0004);
    let dy = ((y[1] - y[0]) * 0.02).min(0.0004);
    slab(
        s,
        inks[1],
        f,
        [u[0] + du, u[1] - du],
        [y[0] + dy, y[1] - dy],
        [d - half, d + 0.0004],
    );
}

/// A number from 0 to 1, always the same ones in turn.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
