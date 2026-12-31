//! Large plain buildings that lean on each other, such as a hospital's: each is an outline between two heights with
//! rows of windows. Where two meet, only what can be seen of their walls is drawn.

use std::borrow::Cow;

use crate::types::*;

use super::{
    kit::wound,
    shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    batch::{contains, edges, outward},
    city::{Mat, Scene},
    map,
};

/// Rows of windows, all alike.
#[derive(Clone, Copy)]
pub struct Rows {
    /// The sill of the lowest row, and how far apart the rows are.
    pub first: f32,
    pub storey: f32,
    pub wide: f32,
    pub high: f32,
    /// How far apart the windows of a row are. The same as `wide` makes one long ribbon.
    pub every: f32,
    pub frame: Ink,
    /// A course of stone over each row, from end to end of the wall.
    pub ledge: Option<Ink>,
}

#[derive(Clone, Copy)]
pub enum Look {
    Blank,
    Rows(Rows),
    /// Glass from its foot to its top, with a band at each floor.
    Glass {
        storey: f32,
        band: Ink,
    },
    /// An open parking deck: the height of its lowest floor above the street, and from floor to floor.
    Deck {
        first: f32,
        storey: f32,
    },
}

#[derive(Clone)]
pub struct Block {
    pub plan: Cow<'static, [[f32; 2]]>,
    pub foot: f32,
    pub top: f32,
    pub wall: Ink,
    pub look: Look,
}

/// A block that is square to the map.
#[macro_export]
macro_rules! square {
    ($x0:expr, $z0:expr, $x1:expr, $z1:expr) => {
        &[[$x0, $z0], [$x0, $z1], [$x1, $z1], [$x1, $z0]]
    };
}

const DARK: Ink = C(0x15171b);
const STEP: f32 = 0.5;

impl Block {
    fn over_street(&self) -> bool {
        let n = self.plan.len() as f32;
        let middle = self.plan.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / n;
        self.foot > map::ground(middle) + 2.2
    }
}

pub fn tops(blocks: &[Block]) -> Vec<(Vec<[f32; 2]>, f32)> {
    blocks.iter().map(|b| (b.plan.to_vec(), b.top)).collect()
}

/// The parts of a wall that show at one place along it, from the lowest.
fn showing(blocks: &[Block], me: usize, p: Vec2, out: Vec2) -> Vec<[f32; 2]> {
    let mut open = vec![[blocks[me].foot, blocks[me].top]];
    for (i, b) in blocks.iter().enumerate().filter(|(i, _)| *i != me) {
        // A later block takes the place of an earlier one whose wall is on the same line.
        if contains(&b.plan, p + out * 0.12) || (i > me && contains(&b.plan, p - out * 0.12)) {
            open = open
                .into_iter()
                .flat_map(|[low, high]| [[low, high.min(b.foot)], [low.max(b.top), high]])
                .filter(|[low, high]| high - low > 0.05)
                .collect();
        }
    }
    open
}

fn same(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 0.01)
}

pub fn draw(s: &mut Scene, blocks: &[Block], roof: Ink) {
    draw_all(s, blocks, Some(roof));
}

/// Draws only the walls, for blocks under pitched roofs that are drawn elsewhere.
pub fn draw_walls(s: &mut Scene, blocks: &[Block]) {
    draw_all(s, blocks, None);
}

/// Without a roof there is no coping either.
fn draw_all(s: &mut Scene, blocks: &[Block], roof: Option<Ink>) {
    for (me, b) in blocks.iter().enumerate() {
        let plan = wound(b.plan.to_vec());
        let cap_dz = (me % 17) as f32 * 0.0004;
        if let Some(roof) = roof {
            let top = b.top - 0.02 - cap_dz;
            let bot = (top - 0.06).max(b.foot);
            ink(
                s,
                if matches!(b.look, Look::Deck { .. }) {
                    M(Mat::Concrete)
                } else {
                    roof
                },
                |batch| {
                    batch.walls(&plan, bot, top);
                    batch.sheet(&plan, top, true);
                    batch.sheet(&plan, bot, false);
                },
            );
        }
        if b.over_street() {
            let bot = b.foot + cap_dz;
            let top = (bot + 0.06).min(b.top);
            if top - bot > 1e-4 {
                ink(s, b.wall, |batch| {
                    batch.walls(&plan, bot, top);
                    batch.sheet(&plan, top, true);
                    batch.sheet(&plan, bot, false);
                });
            }
        }
        for (edge_idx, (from, to)) in edges(&plan).enumerate() {
            let out = outward(from, to);
            let f = Face::new((from + to) / 2.0, out);
            let f = Face {
                at: f.at.with_y(0.0),
                ..f
            };
            let half = from.distance(to) / 2.0;
            let n = ((half * 2.0 / STEP).ceil() as usize).max(1);
            let u = |i: usize| -half + 2.0 * half * i as f32 / n as f32;
            let shows = |u: f32| showing(blocks, me, f.p(u, 0.0, 0.0).xz(), out.xz());
            let middle = |i: usize| (u(i) + u(i + 1)) / 2.0;
            let cuts: Vec<Vec<[f32; 2]>> = (0..n).map(|i| shows(middle(i))).collect();
            // Where a stretch ends. If another block begins to hide the wall between two steps, the place is searched
            // for, so that no slit is left beside it.
            let end_of = |k: usize| {
                if k == n {
                    return half;
                }
                let (mut a, mut b) = (middle(k - 1), middle(k));
                for _ in 0..10 {
                    let c = (a + b) / 2.0;
                    if same(&shows(c), &cuts[k - 1]) { a = c } else { b = c }
                }
                (a + b) / 2.0
            };
            let mut from = -half;
            let mut i = 0;
            let mut seg = 0usize;
            while i < n {
                let end = (i..n).find(|&k| !same(&cuts[k], &cuts[i])).unwrap_or(n);
                let to = end_of(end);
                for (cut_idx, &[low, high]) in cuts[i].iter().enumerate() {
                    let key = me * 17 + edge_idx * 7 + seg * 3 + cut_idx;
                    side(s, b, f, [from, to], [low, high], roof.is_some(), key);
                }
                from = to;
                i = end;
                seg += 1;
            }
        }
    }
}

/// One stretch of wall, with whatever is in it.
fn side(s: &mut Scene, b: &Block, f: Face, [a, z]: [f32; 2], [low, high]: [f32; 2], coping: bool, key: usize) {
    let long = z - a;
    let foot = b.foot;
    // Slight per-panel depth and edge stagger keeps adjacent wall cuts, foundation bands, and corners
    // sealed without sharing exact coplanar edges.
    let wall_panel = |s: &mut Scene, paint: Ink| {
        let d_front = -0.0001 * (key % 17) as f32;
        let d_back = -0.007 - 0.0003 * (key % 13) as f32;
        let pad = 0.00025 * (1 + key % 11) as f32;
        slab(
            s,
            paint,
            f,
            [a - pad, z + pad],
            [low - pad, high + pad],
            [d_back, d_front],
        );
    };
    let cz = (key % 13) as f32 * 0.00025;
    match b.look {
        Look::Deck { first, storey } => {
            wall_panel(s, DARK);
            let mut y = foot + first;
            while y < high + 0.1 {
                let (v0, v1) = ((y - 0.5).max(low), (y + 1.0).min(high + 1.0));
                if v1 - v0 > 0.2 {
                    slab(s, b.wall, f, [a, z], [v0, v1], [-0.1 - cz, 0.16 - cz]);
                }
                y += storey;
            }
            let bays = (long / 8.5).round().max(1.0) as usize;
            for i in 0..=bays {
                let u = (a + long * i as f32 / bays as f32).clamp(a + 0.3, (z - 0.3).max(a + 0.3));
                slab(s, b.wall, f, [u - 0.3, u + 0.3], [low, high], [-0.101 - cz, 0.1 - cz]);
            }
            return;
        }
        Look::Glass { storey, band } => {
            wall_panel(s, PANE);
            let bars = (long / 1.5).round().max(1.0) as usize;
            let mut y = foot;
            while y < high {
                let (v0, v1) = ((y - 0.55).max(low), (y + 0.55).min(high));
                if v1 - v0 > 0.1 {
                    slab(s, band, f, [a, z], [v0, v1], [-0.05 - cz, 0.05 - cz]);
                }
                // Some rooms have their lamps on.
                let (v0, v1) = ((y + 0.6).max(low), (y + storey - 0.6).min(high));
                for i in 0..bars {
                    if v1 - v0 > 0.5 && s.random() < 0.3 {
                        let at = |k: usize| a + long * k as f32 / bars as f32;
                        panel(s, M(Mat::LitWindow), f, [at(i), at(i + 1)], [v0, v1], 0.01);
                    }
                }
                y += storey;
            }
            for i in 0..=bars {
                let u = (a + long * i as f32 / bars as f32).clamp(a + 0.03, z - 0.03);
                slab(
                    s,
                    M(Mat::Steel),
                    f,
                    [u - 0.03, u + 0.03],
                    [low, high],
                    [-0.051 - cz, 0.08 - cz],
                );
            }
        }
        Look::Blank => wall_panel(s, b.wall),
        Look::Rows(r) => {
            wall_panel(s, b.wall);
            let ribbon = r.every <= r.wide;
            let room = long - 1.2;
            let count = if ribbon {
                1
            } else {
                (room / r.every).floor().max(0.0) as usize
            };
            let mut y = foot + r.first;
            while y + r.high < b.top - 0.4 {
                if y > low + 0.4 && y + r.high < high - 0.3 && room > r.wide {
                    for i in 0..count {
                        let (u, wide) = if ribbon {
                            ((a + z) / 2.0, room)
                        } else {
                            (
                                (a + z) / 2.0 + (i as f32 - (count as f32 - 1.0) / 2.0) * r.every,
                                r.wide,
                            )
                        };
                        window(s, f, u, [y, y + r.high], wide, r.frame);
                    }
                }
                if let Some(ink) = r.ledge.filter(|_| y + r.high + 0.4 < high && y > low) {
                    slab(
                        s,
                        ink,
                        f,
                        [a, z],
                        [y + r.high + 0.05 + cz, y + r.high + 0.3 + cz],
                        [-cz, 0.22 - cz],
                    );
                }
                y += r.storey;
            }
        }
    }
    // A coping where the wall ends in the open.
    if coping && high > b.top - 0.01 {
        slab(
            s,
            b.wall,
            f,
            [a, z],
            [high - 0.02 - cz, high + 0.55 - cz],
            [-0.3 - cz, -cz],
        );
        slab(
            s,
            M(Mat::Steel),
            f,
            [a, z],
            [high + 0.548 - cz, high + 0.63 - cz],
            [-0.34 - cz, 0.05 - cz],
        );
    }
}

fn window(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], wide: f32, frame: Ink) {
    let h = wide / 2.0;
    slab(s, frame, f, [u - h, u + h], [low, high], [0.0, 0.04]);
    let panes = (wide / 1.3).round().max(1.0) as usize;
    let mut lit = s.random() < 0.18;
    for i in 0..panes {
        let at = |k: usize| u - h + wide * k as f32 / panes as f32;
        // A long ribbon belongs to many rooms.
        if i > 0 && i % 4 == 0 {
            lit = s.random() < 0.18;
        }
        panel(
            s,
            if lit { M(Mat::LitWindow) } else { PANE },
            f,
            [at(i) + 0.05, at(i + 1) - 0.05],
            [low + 0.06, high - 0.06],
            0.05,
        );
    }
}
