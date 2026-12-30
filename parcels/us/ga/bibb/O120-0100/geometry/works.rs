//! Building in ribbed steel: walls with their openings, stairs, rails and floors, in the axes of a building that stands askew.

use glam::{Vec2, Vec3};

use super::super::{
    five_star_stadium::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        block,
    },
};
use crate::city::{
    Mat, Scene,
    world::{
        kit::{Frame, Model, wound},
        parcel::Door,
    },
};

pub const RIBBED: Ink = C(0xbdb8ab);
pub const RED: Ink = C(0xa3222b);
pub const BLACK: Ink = C(0x1b1d1f);
pub const STEEL: Ink = C(0xa9afb1);
pub const CONCRETE: Ink = C(0xaaa79f);

/// How thick the walls are, and how far apart their ribs, how wide and how proud.
const WALL: f32 = 0.1;
const RIB: [f32; 3] = [0.45, 0.1, 0.03];

/// The way that a wall runs: along `u` at a `v`, or along `v` at a `u`.
#[derive(Clone, Copy)]
pub enum Run {
    U(f32),
    V(f32),
}

/// What a wall has besides its sheet.
#[derive(Clone, Copy, PartialEq)]
pub enum Finish {
    /// Ribs on both sides.
    Ribs,
    /// Ribs, and a red cap where it reaches its full height.
    Capped,
    Plain,
}

/// Something drawn: its color, its outline in the building's axes, and its lowest and highest height.
type Piece = (Ink, [f32; 4], [f32; 2]);
type Bar = (Ink, Vec3, Vec3, f32);

/// The parts of a building. Heights are above its floor.
pub struct Works {
    pub m: Model,
    pub frame: Frame,
    pub base: f32,
    /// What is built now is inside, and is not drawn from afar.
    pub inside: bool,
    pieces: [Vec<Piece>; 2],
    bars: [Vec<Bar>; 2],
}

impl Works {
    pub fn new(frame: Frame, base: f32) -> Self {
        Works {
            m: Model::default(),
            frame,
            base,
            inside: false,
            pieces: Default::default(),
            bars: Default::default(),
        }
    }

    pub fn at(&self, [u, v]: [f32; 2], h: f32) -> Vec3 {
        let p = self.frame.at(u, v);
        Vec3::new(p.x, self.base + h, p.y)
    }

    pub fn put(&mut self, ink: Ink, plan: [f32; 4], heights: [f32; 2]) {
        self.pieces[usize::from(self.inside)].push((ink, plan, heights));
    }

    pub fn felt(&mut self, plan: [f32; 4], [low, high]: [f32; 2]) {
        self.m
            .felt
            .push((wound(self.frame.rect(plan)), self.base + low, self.base + high));
    }

    pub fn solid(&mut self, ink: Ink, plan: [f32; 4], heights: [f32; 2]) {
        self.put(ink, plan, heights);
        self.felt(plan, heights);
    }

    pub fn bar(&mut self, ink: Ink, a: Vec3, b: Vec3, thick: f32) {
        self.bars[usize::from(self.inside)].push((ink, a, b, thick));
    }

    pub fn floor(&mut self, plan: [f32; 4], h: f32, thick: f32, [top, under]: [Mat; 2]) {
        self.m.floor(self.frame.rect(plan), self.base + h, thick, top, under);
    }

    /// A wall from one place to another along its run. Each opening is from where to where along it, and its foot and head.
    pub fn wall(
        &mut self,
        ink: Ink,
        run: Run,
        [from, to]: [f32; 2],
        [low, high]: [f32; 2],
        openings: &[[f32; 4]],
        finish: Finish,
    ) {
        let plan = |a: f32, b: f32, near: f32, far: f32| match run {
            Run::U(v) => [a, v + near, b, v + far],
            Run::V(u) => [u + near, a, u + far, b],
        };
        let mut cuts: Vec<f32> = openings
            .iter()
            .flat_map(|o| [o[0], o[1]])
            .chain([from, to])
            .map(|s| s.clamp(from, to))
            .collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup();
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let mut gaps: Vec<[f32; 2]> = openings
                .iter()
                .filter(|o| (a + b) / 2.0 > o[0] && (a + b) / 2.0 < o[1])
                .map(|o| [o[2], o[3]])
                .collect();
            gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut foot = low;
            for [sill, head] in gaps.into_iter().chain([[high, high]]) {
                let top = sill.min(high);
                if top - foot > 0.02 {
                    self.solid(ink, plan(a, b, -WALL / 2.0, WALL / 2.0), [foot, top]);
                    if finish != Finish::Plain {
                        let [every, wide, proud] = RIB;
                        let first = ((a + wide) / every).ceil() as i32;
                        for s in (first..).map(|i| i as f32 * every).take_while(|s| s + wide < b) {
                            self.put(
                                ink,
                                plan(s, s + wide, -WALL / 2.0 - proud, WALL / 2.0 + proud),
                                [foot + 0.01, top - 0.01],
                            );
                        }
                    }
                    if finish == Finish::Capped && top == high {
                        // The caps of two walls that meet are not in one plane.
                        let over = if matches!(run, Run::U(_)) { 0.06 } else { 0.05 };
                        self.put(RED, plan(a, b, -0.11, 0.11), [high - 0.12, high + over]);
                    }
                }
                foot = foot.max(head);
            }
        }
    }

    /// The red trim on a corner.
    pub fn corner(&mut self, [u, v]: [f32; 2], [low, high]: [f32; 2]) {
        self.put(RED, [u - 0.12, v - 0.12, u + 0.12, v + 0.12], [low, high + 0.08]);
    }

    /// A rail of two bars with a post at each end, at a height.
    pub fn rail(&mut self, a: [f32; 2], b: [f32; 2], [ha, hb]: [f32; 2]) {
        for up in [0.5, 1.0] {
            self.bar(STEEL, self.at(a, ha + up), self.at(b, hb + up), 0.045);
        }
        for (p, h) in [(a, ha), (b, hb)] {
            self.bar(STEEL, self.at(p, h), self.at(p, h + 1.02), 0.045);
        }
        let (low, high) = (self.base + ha.min(hb), self.base + ha.max(hb) + 1.05);
        self.m
            .edge(self.frame.at(a[0], a[1]), self.frame.at(b[0], b[1]), 0.05, low, high);
    }

    /// Chains across a gap, which stop a player as a rail does.
    pub fn chains(&mut self, a: [f32; 2], b: [f32; 2], h: f32) {
        for up in [0.45, 0.95] {
            let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            self.bar(STEEL, self.at(a, h + up), self.at(middle, h + up - 0.07), 0.025);
            self.bar(STEEL, self.at(middle, h + up - 0.07), self.at(b, h + up), 0.025);
        }
        self.m.edge(
            self.frame.at(a[0], a[1]),
            self.frame.at(b[0], b[1]),
            0.05,
            self.base + h,
            self.base + h + 1.0,
        );
    }

    /// A flight of steel steps from its foot to its head, with a rail on the sides that are asked for: to the left and to the right of who goes up.
    pub fn flight(&mut self, foot: [f32; 2], head: [f32; 2], wide: f32, [low, high]: [f32; 2], rails: [bool; 2]) {
        let (a, b) = (self.frame.at(foot[0], foot[1]), self.frame.at(head[0], head[1]));
        self.m.ramp(
            a,
            b,
            wide,
            self.base + low,
            self.base + high,
            0.03,
            Mat::Metal,
            Mat::Metal,
        );
        // Under the first flights a player's head can touch a tread before their
        // feet reach the slope. Keep the body clear where there is no headroom.
        // The low collision volume stays below the feet of anyone climbing.
        if low < 1.8 {
            let at = |h: f32| a.lerp(b, ((h - low) / (high - low)).clamp(0.0, 1.0));
            self.m
                .edge(at(1.0), at(1.85), wide, self.base + low.min(0.0), self.base + 0.45);
        }
        let count = ((high - low) / 0.165).round() as usize;
        let (step, half) = (1.0 / count as f32, wide / 2.0);
        let way = Vec2::new(head[0] - foot[0], head[1] - foot[1]);
        for i in 0..count {
            let [p, q] = [i, i + 1].map(|i| Vec2::from(foot) + way * step * i as f32);
            let plan = if way.x.abs() > way.y.abs() {
                [p.x.min(q.x), p.y - half, p.x.max(q.x), p.y + half]
            } else {
                [p.x - half, p.y.min(q.y), p.x + half, p.y.max(q.y)]
            };
            let top = low + (high - low) * step * (i + 1) as f32 - 0.02;
            self.put(STEEL, plan, [top - 0.04, top]);
        }
        // To the left of the way in these axes, where `v` runs to the right of `u`.
        let left = Vec2::new(way.y, -way.x).normalize() * half;
        for (side, railed) in [(left, rails[0]), (-left, rails[1])] {
            let ends = [foot, head].map(|p| [p[0] + side.x, p[1] + side.y]);
            self.bar(STEEL, self.at(ends[0], low + 0.05), self.at(ends[1], high + 0.05), 0.12);
            if railed {
                self.rail(ends[0], ends[1], [low, high]);
            }
        }
    }

    /// A door of steel. `hinge` is where it hangs, `along` the way to its latch, and `into` the way that it opens.
    pub fn door(&self, id: &'static str, hinge: [f32; 2], along: [f32; 2], into: [f32; 2], h: f32, width: f32) -> Door {
        let way = |[u, v]: [f32; 2]| self.frame.u * u + self.frame.v * v;
        Door {
            id,
            label: "Door",
            hinge: self.at(hinge, h),
            along: way(along),
            into: way(into),
            width,
            height: 2.1,
            mat: Mat::Charcoal,
            panes: 0,
            open: false,
        }
    }

    pub fn draw(&self, s: &mut Scene) {
        self.m.draw(s);
        self.draw_layer(s, 0);
    }

    fn draw_layer(&self, s: &mut Scene, layer: usize) {
        let along = Vec3::new(self.frame.u.x, 0.0, self.frame.u.y);
        for &(ink, [u0, v0, u1, v1], [low, high]) in &self.pieces[layer] {
            block(
                s,
                ink,
                self.at([(u0 + u1) / 2.0, (v0 + v1) / 2.0], (low + high) / 2.0),
                along,
                Vec3::new(u1 - u0, high - low, v1 - v0),
            );
        }
        for &(ink, a, b, thick) in &self.bars[layer] {
            beam(s, ink, a, b, thick, thick);
        }
    }
}
