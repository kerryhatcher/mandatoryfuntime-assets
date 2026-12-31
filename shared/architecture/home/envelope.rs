//! Outer wall runs from each storey footprint. Only edges exposed to air receive openings.
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex},
};

use super::*;
use crate::city::world::runs::{self, Fill, Leaf, Run, Side, member};

/// Heights are over the main floor, and places in the frame of the house.
pub struct Envelope {
    /// What the names of its doors start with.
    pub name: &'static str,
    /// The floor and the ceiling of each storey, from the main floor up.
    pub storeys: &'static [[f32; 2]],
    pub trim: Ink,
    pub rooms: &'static [Section],
}

#[derive(Clone, Copy)]
pub struct Section {
    pub level: usize,
    /// To the middle of the walls between rooms, and to the outer face of the walls of the house.
    pub plan: [f32; 4],
}

/// How thick the walls are: the outer ones, and those between rooms.
const OUTER: f32 = 0.16;
const INNER: f32 = 0.12;
const NEAR: f32 = 0.03;
/// How far under a floor the walls below it end.
const SEAM: f32 = 0.02;

/// A stretch of wall with the same rooms along it. `across` tells whether it lies along `u`.
struct Edge {
    level: usize,
    across: bool,
    line: f32,
    span: [f32; 2],
    /// The rooms on its lower and its higher side.
    rooms: [Option<usize>; 2],
    high: f32,
}

impl Edge {
    fn outer(&self) -> bool {
        self.rooms.contains(&None)
    }
    /// Which wall of the house it is.
    fn on(&self) -> Option<On> {
        match (self.across, self.rooms) {
            (true, [None, Some(_)]) => Some(On::Front(self.line)),
            (true, [Some(_), None]) => Some(On::Back(self.line)),
            (false, [None, Some(_)]) => Some(On::Left(self.line)),
            (false, [Some(_), None]) => Some(On::Right(self.line)),
            _ => None,
        }
    }
    fn place(&self, along: f32) -> [f32; 2] {
        if self.across {
            [along, self.line]
        } else {
            [self.line, along]
        }
    }
    fn touches(&self, along: f32) -> bool {
        self.span[0] - NEAR < along && along < self.span[1] + NEAR
    }
}

/// The walls of the rooms: each with what it is made of, and the openings of the house that are in it.
pub(super) struct Walls {
    edges: Vec<(Edge, Run)>,
    /// The windows and doors that go through: the wall, the place along it, and from and to in height.
    taken: Vec<(On, f32, f32, [f32; 2])>,
}

impl Walls {
    pub(super) fn opens(&self, on: On, u: f32, o: &Hole) -> bool {
        self.taken
            .iter()
            .any(|&(w, at, _, y)| same(w, on) && (at - u).abs() < 0.01 && (y[0] - o.y[0]).abs() < 0.01)
    }
}

pub(super) fn same(a: On, b: On) -> bool {
    match (a, b) {
        (On::Front(a), On::Front(b))
        | (On::Back(a), On::Back(b))
        | (On::Left(a), On::Left(b))
        | (On::Right(a), On::Right(b)) => (a - b).abs() < NEAR,
        _ => false,
    }
}

/// A name that lasts, and is the same one each time.
fn lasting(name: String) -> &'static str {
    static NAMES: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Mutex::default);
    let mut names = NAMES.lock().unwrap();
    if let Some(old) = names.get(name.as_str()) {
        return old;
    }
    let new: &'static str = Box::leak(name.into_boxed_str());
    names.insert(new);
    new
}

/// What is left of a rectangle outside of others.
fn has(r: [f32; 4], [u, v]: [f32; 2]) -> bool {
    r[0] < u && u < r[2] && r[1] < v && v < r[3]
}

impl Home {
    /// Whether a part has rooms in it.
    pub(super) fn is_hollow(&self, p: &Part) -> bool {
        let [a, b, c, d] = p.plan;
        self.envelope.is_some_and(|i| {
            p.from.is_none()
                && i.rooms
                    .iter()
                    .any(|r| r.level == 0 && has(r.plan, [(a + c) / 2.0 + 0.013, (b + d) / 2.0 + 0.017]))
        })
    }

    /// Whether a turret or bay reaches into rooms, so that only its outer sides are built.
    pub(super) fn is_bay(&self, t: &Turret) -> bool {
        let [u, v] = t.middle;
        let r = t.r;
        self.parts.iter().any(|p| {
            self.is_hollow(p) && p.plan[0] < u + r && u - r < p.plan[2] && p.plan[1] < v + r && v - r < p.plan[3]
        })
    }

    /// The outer sides of the bays: from left to right as seen from outside, with their foot and their top.
    fn bays(&self) -> Vec<([[f32; 2]; 2], [f32; 2])> {
        let mut all = Vec::new();
        for t in self.turrets.iter().filter(|t| self.is_bay(t)) {
            let corner = |i: usize| {
                let a = PI / t.sides as f32 * (2 * i + 1) as f32;
                vec2(t.middle[0] + a.sin() * t.r, t.middle[1] - a.cos() * t.r)
            };
            let foot = t
                .from
                .map_or_else(|| self.foot(&self.round(t, 0.0)), |y| self.floor + y);
            for i in 0..t.sides {
                let (a, b) = (corner(i), corner((i + 1) % t.sides));
                let free = |p: Vec2| {
                    !self.parts.iter().any(|q| {
                        self.is_hollow(q)
                            && has(
                                [q.plan[0] + 0.06, q.plan[1] + 0.06, q.plan[2] - 0.06, q.plan[3] - 0.06],
                                p.into(),
                            )
                    })
                };
                let mut from: Option<Vec2> = None;
                for k in 0..=16 {
                    let p = a.lerp(b, k as f32 / 16.0);
                    match (free(p), from) {
                        (true, None) => from = Some(p),
                        (false, Some(q)) => {
                            all.push(([q.into(), p.into()], [foot, self.floor + t.eaves]));
                            from = None
                        }
                        _ => {}
                    }
                }
                if let Some(q) = from.filter(|q| q.distance(b) > 0.02) {
                    all.push(([q.into(), b.into()], [foot, self.floor + t.eaves]));
                }
            }
        }
        all
    }

    fn eaves_at(&self, p: [f32; 2]) -> f32 {
        self.parts
            .iter()
            .filter(|q| q.from.is_none() && has(q.plan, p))
            .map(|q| q.eaves)
            .fold(0.0, f32::max)
    }

    fn edges(&self, i: &Envelope) -> Vec<Edge> {
        let mut all: Vec<Edge> = Vec::new();
        for level in 0..i.storeys.len() {
            for across in [false, true] {
                let k = usize::from(across);
                let sorted = |mut list: Vec<f32>| {
                    list.sort_by(f32::total_cmp);
                    list.dedup_by(|a, b| (*a - *b).abs() < NEAR);
                    list
                };
                let of_level = || i.rooms.iter().enumerate().filter(move |(_, r)| r.level == level);
                let lines = sorted(of_level().flat_map(|(_, r)| [r.plan[k], r.plan[k + 2]]).collect());
                let breaks = sorted(
                    i.rooms
                        .iter()
                        .filter(|r| r.level.abs_diff(level) < 2)
                        .flat_map(|r| [r.plan[1 - k], r.plan[3 - k]])
                        .collect(),
                );
                for line in lines {
                    for w in breaks.windows(2) {
                        let middle = (w[0] + w[1]) / 2.0;
                        let find = |end: usize| {
                            of_level()
                                .find(|(_, r)| {
                                    (r.plan[k + end] - line).abs() < NEAR
                                        && r.plan[1 - k] < middle
                                        && middle < r.plan[3 - k]
                                })
                                .map(|(n, _)| n)
                        };
                        let rooms = [find(2), find(0)];
                        if rooms == [None, None] {
                            continue;
                        }
                        let beside = |by: f32| {
                            if across {
                                [middle, line + by]
                            } else {
                                [line + by, middle]
                            }
                        };
                        let up = |by: f32| i.rooms.iter().any(|r| r.level == level + 1 && has(r.plan, beside(by)));
                        let over = (rooms[0].is_some() && up(-0.1)) || (rooms[1].is_some() && up(0.1));
                        // Under the boards of the floor above, which go on over it.
                        let high = if over {
                            i.storeys[level + 1][0] - SEAM
                        } else if rooms.contains(&None) {
                            self.eaves_at(beside(if rooms[0].is_some() { -0.1 } else { 0.1 }))
                        } else {
                            i.storeys[level][1] + 0.046
                        };
                        match all.last_mut() {
                            Some(e)
                                if e.level == level
                                    && e.across == across
                                    && e.line == line
                                    && e.rooms == rooms
                                    && (e.span[1] - w[0]).abs() < 0.001
                                    && (e.high - high).abs() < 0.01 =>
                            {
                                e.span[1] = w[1]
                            }
                            _ => all.push(Edge {
                                level,
                                across,
                                line,
                                span: [w[0], w[1]],
                                rooms,
                                high,
                            }),
                        }
                    }
                }
            }
        }
        all
    }

    /// The boundary of the combined floor sections.
    pub(super) fn outer_walls(&self) -> Option<Walls> {
        let i = self.envelope?;
        let site = self.site();
        let edges: Vec<_> = self.edges(i).into_iter().filter(Edge::outer).collect();
        let mut taken = Vec::new();
        let mut doors = 0;
        let runs: Vec<Run> = edges
            .iter()
            .map(|e| {
                let [floor, _] = i.storeys[e.level];
                let side = |n: Option<usize>| match n {
                    Some(_) => Side {
                        wall: self.coat.wall,
                        trim: i.trim,
                        kind: runs::Kind::Plain,
                        floor: Some(self.floor + floor),
                    },
                    None => {
                        let inner = i.rooms[e.rooms.iter().flatten().next().copied().unwrap()].plan;
                        let part = self.parts.iter().rfind(|p| {
                            self.is_hollow(p) && has(p.plan, [(inner[0] + inner[2]) / 2.0, (inner[1] + inner[3]) / 2.0])
                        });
                        Side {
                            wall: part.and_then(|p| p.wall).unwrap_or(self.coat.wall),
                            trim: self.coat.trim,
                            kind: runs::Kind::Plain,
                            floor: None,
                        }
                    }
                };
                // The front of a wall between rooms looks to the lower side.
                let turned = e.rooms[1].is_none();
                let sides = if turned {
                    [side(None), side(e.rooms[0])]
                } else {
                    [side(e.rooms[0]), side(e.rooms[1])]
                };
                let mut span = e.span;
                if !e.outer() {
                    for (end, sign) in [(0, -1.0), (1, 1.0)] {
                        let p = e.span[end];
                        let others = || edges.iter().filter(|o| o.level == e.level);
                        let goes_on = others().any(|o| {
                            o.across == e.across && (o.line - e.line).abs() < NEAR && (o.span[1 - end] - p).abs() < NEAR
                        });
                        let crossing = || {
                            others().filter(|o| o.across != e.across && (o.line - p).abs() < NEAR && o.touches(e.line))
                        };
                        if goes_on {
                        } else if crossing().any(Edge::outer) {
                            span[end] -= sign * (OUTER - 0.05);
                        } else if crossing()
                            .all(|o| (o.span[0] - e.line).abs() < NEAR || (o.span[1] - e.line).abs() < NEAR)
                            && crossing().count() == 1
                        {
                            span[end] += sign * INNER / 2.0;
                        }
                    }
                }
                let line = if e.outer() { e.line } else { e.line - INNER / 2.0 };
                let place = |along: f32| {
                    if e.across { [along, line] } else { [line, along] }
                };
                // From left to right as seen from its front.
                let forward = e.across != turned;
                let ends = if forward { span } else { [span[1], span[0]] };
                let along = |x: f32| (x - ends[0]).abs();
                let mut holes = Vec::new();
                let through = |at: f32, half: f32, y: [f32; 2], fill: Fill| {
                    let (p, q) = (along(at - half), along(at + half));
                    runs::Hole {
                        at: [p.min(q), p.max(q)],
                        y: y.map(|y| self.floor + y),
                        fill,
                    }
                };
                if let Some(on) = e.on() {
                    for (_, list) in self.walls.iter().filter(|(w, _)| same(*w, on)) {
                        for (o, &at) in list.iter().flat_map(|o| o.at.iter().map(move |at| (o, at))) {
                            let [_, ceiling] = i.storeys[e.level];
                            if at - o.half < span[0] - 0.01
                                || at + o.half > span[1] + 0.01
                                || o.y[0] < floor - 0.1
                                || o.y[1] > ceiling + 0.05
                                || matches!(o.kind, Kind::Garage | Kind::Louvre)
                            {
                                continue;
                            }
                            let mut hang = |half: f32, high: f32, panes: usize| {
                                doors += 1;
                                let id = lasting(format!("{}_out_{doors}", i.name));
                                let label = match on {
                                    On::Front(_) => "Front door",
                                    On::Back(_) => "Back door",
                                    _ => "Side door",
                                };
                                let left = along(at) < along(span[0]).max(along(span[1])) / 2.0;
                                holes.push(through(
                                    at,
                                    half,
                                    [floor, high],
                                    Fill::Door(Leaf {
                                        id,
                                        label,
                                        mat: nearest_of(self.coat.door),
                                        panes,
                                        back: true,
                                        left,
                                        open: false,
                                    }),
                                ));
                            };
                            match o.kind {
                                Kind::Open => holes.push(through(at, o.half, [floor, o.y[1]], Fill::Open)),
                                Kind::Inner(label) => {
                                    doors += 1;
                                    let id = lasting(format!("{}_in_{doors}", i.name));
                                    holes.push(through(
                                        at,
                                        o.half,
                                        [floor, o.y[1]],
                                        Fill::Door(Leaf {
                                            id,
                                            label,
                                            mat: Mat::Trim,
                                            panes: 0,
                                            back: true,
                                            left: true,
                                            open: true,
                                        }),
                                    ));
                                }
                                Kind::Door => hang(o.half, o.y[1], 0),
                                Kind::Glazed => hang(o.half, o.y[1], 1),
                                // A pair of glass doors, of a shop or under a half round.
                                Kind::Arched(_) | Kind::Shop if o.y[0] < floor + 0.1 => {
                                    doors += 1;
                                    let [id, other] =
                                        ["left", "right"].map(|side| lasting(format!("{}_out_{doors}_{side}", i.name)));
                                    let leaf = Leaf {
                                        id,
                                        label: "Front door",
                                        mat: nearest_of(self.coat.door),
                                        panes: 1 + crate::city::world::parcel::ALL_GLASS,
                                        back: true,
                                        left: true,
                                        open: false,
                                    };
                                    holes.push(through(at, o.half, [floor, o.y[1]], Fill::Pair(leaf, other)));
                                }
                                Kind::Entrance => {
                                    hang(0.5, o.y[1], 0);
                                    for way in [-0.77, 0.77] {
                                        holes.push(through(at + way, 0.14, [floor + 0.55, o.y[1]], Fill::Glass(1)));
                                    }
                                    holes.push(through(at, 0.91, [o.y[1] + 0.14, o.y[1] + 0.48], Fill::Glass(3)));
                                }
                                _ => holes.push(through(at, o.half, o.y, Fill::Glass(1))),
                            }
                            taken.push((on, at, if o.kind == Kind::Entrance { 0.91 } else { o.half }, o.y));
                        }
                    }
                }
                let foot = match (e.outer(), e.level) {
                    (true, 0) => self.foot(&site.plan(i.rooms[e.rooms.iter().flatten().next().copied().unwrap()].plan)),
                    (true, _) => self.floor + floor - SEAM - 0.002,
                    _ => self.floor + floor - 0.1,
                };
                let [a, b] = ends.map(|p| {
                    let [u, v] = place(p);
                    site.at(u, v)
                });
                // A wall that ends below the main floor is all base.
                let sill = self.floor + e.high.min(-0.22);
                Run {
                    a,
                    b,
                    sides,
                    thick: if e.outer() {
                        [0.05, OUTER - 0.05]
                    } else {
                        [INNER / 2.0; 2]
                    },
                    foot,
                    high: self.floor + e.high,
                    crown: Vec::new(),
                    lights: Vec::new(),
                    base: (e.outer() && e.level == 0 && foot < sill).then_some((sill, self.coat.base)),
                    holes,
                }
            })
            .collect();
        Some(Walls {
            edges: edges.into_iter().zip(runs).collect(),
            taken,
        })
    }

    /// Where boards on a wall of a hollow part must stop at a height: at openings, and where rooms are on both sides.
    pub(super) fn stops(&self, walls: &Walls, on: On, y: f32) -> Vec<[f32; 2]> {
        let Some(i) = self.envelope else {
            return Vec::new();
        };
        let y = y - self.floor;
        let flip = match on {
            On::Front(_) | On::Right(_) => 1.0,
            _ => -1.0,
        };
        let turned = |a: f32, b: f32| if flip > 0.0 { [a, b] } else { [-b, -a] };
        let open = walls
            .taken
            .iter()
            .filter(|t| same(t.0, on) && t.3[0] - 0.12 < y && y < t.3[1] + if t.2 > 0.9 { 0.6 } else { 0.18 })
            .map(|t| turned(t.1 - t.2 - 0.1, t.1 + t.2 + 0.1));
        let (k, line, out) = match on {
            On::Front(v) => (1, v, -0.1),
            On::Back(v) => (1, v, 0.1),
            On::Left(u) => (0, u, -0.1),
            On::Right(u) => (0, u, 0.1),
        };
        let next = |level: usize| i.storeys.get(level + 1).map_or(i.storeys[level][1] + 0.1, |s| s[0]);
        let rooms = i
            .rooms
            .iter()
            .filter(|r| {
                (r.plan[k] < line + out && line + out < r.plan[k + 2])
                    && i.storeys[r.level][0] - 0.4 < y
                    && y < next(r.level)
            })
            .map(|r| turned(r.plan[1 - k], r.plan[3 - k]));
        open.chain(rooms).collect()
    }

    pub fn doors(&self) -> Vec<Door> {
        self.outer_walls().map_or(Vec::new(), |w| {
            w.edges.iter().flat_map(|(_, run)| run.doors()).collect()
        })
    }

    pub(super) fn draw_envelope(&self, s: &mut Scene, walls: &Walls) {
        let Some(i) = self.envelope else { return };
        let site = self.site();
        for (bay_idx, ([a, b], [low, high])) in self.bays().into_iter().enumerate() {
            let (f, half) = site.between(a, b);
            let sill = (self.floor - 0.22).clamp(low, high);
            let dz = (bay_idx % 2) as f32 * 0.0004;
            if sill - low > 0.01 {
                slab(
                    s,
                    self.coat.base,
                    f,
                    [-half, half],
                    [low - dz, sill + 0.002 - dz],
                    [-0.062 - dz, 0.002 - dz],
                );
            }
            if high - sill > 0.01 {
                slab(
                    s,
                    self.coat.wall,
                    f,
                    [-half, half],
                    [sill - dz, high - dz],
                    [-0.06 - dz, -dz],
                );
            }
        }
        // What is behind the windows and doors while the rooms are not there: a little within the outer walls.
        for (level, &[low, high]) in i.storeys.iter().enumerate() {
            let plan: Vec<_> = i.rooms.iter().filter(|r| r.level == level).map(|r| r.plan).collect();
            s.dark(
                &plan,
                OUTER + 0.04,
                [self.floor + low - 0.15, self.floor + high + 0.1],
                |u, v| site.at(u, v),
            );
        }
        for (_, run) in &walls.edges {
            run.draw_apart(s);
        }
        self.draw_slits(s, walls);
    }

    fn draw_slits(&self, s: &mut Scene, walls: &Walls) {
        let site = self.site();
        for (n, (e, run)) in walls.edges.iter().enumerate() {
            for (o, next) in walls.edges.iter().skip(n + 1).filter(|(o, _)| {
                o.level == e.level && o.across == e.across && (o.line - e.line).abs() < NEAR && o.outer() == e.outer()
            }) {
                let Some(at) = [(e.span[1], o.span[0]), (o.span[1], e.span[0])]
                    .iter()
                    .find(|(a, b)| (a - b).abs() < NEAR)
                    .map(|p| p.0)
                else {
                    continue;
                };
                for k in 0..2 {
                    if e.rooms[k] != o.rooms[k] {
                        continue;
                    }
                    let out = if k == 0 { -1.0 } else { 1.0 };
                    let from = if !e.outer() {
                        INNER / 2.0
                    } else if e.rooms[k].is_none() {
                        0.0
                    } else {
                        OUTER
                    };
                    let [u, v] = e.place(at);
                    let [u, v] = if e.across {
                        [u, v + out * from]
                    } else {
                        [u + out * from, v]
                    };
                    let f = match (e.across, k) {
                        (true, 0) => site.facing(v),
                        (true, _) => site.behind(v),
                        (false, 0) => site.left(u),
                        _ => site.right(u),
                    };
                    let along = match (e.across, k) {
                        (true, 0) => u,
                        (true, _) => -u,
                        (false, 0) => -v,
                        _ => v,
                    };
                    let front = (k == 1) == e.rooms[1].is_none() || (!e.outer() && k == 0);
                    let look = run.sides[usize::from(!front)];
                    let low = look.floor.unwrap_or(run.foot);
                    let strip = |s: &mut Scene| {
                        slab(
                            s,
                            look.wall,
                            f,
                            [along - 0.014, along + 0.014],
                            [low, run.high.min(next.high)],
                            [-0.04, 0.0],
                        )
                    };
                    if e.rooms[k].is_some() {
                        ()
                    } else {
                        strip(s)
                    }
                    if let (None, Some((top, ink))) = (look.floor, run.base) {
                        slab(
                            s,
                            ink,
                            f,
                            [along - 0.012, along + 0.012],
                            [run.foot - 0.002, top],
                            [-0.042, 0.018],
                        );
                    }
                }
            }
        }
    }

    pub(super) fn draw_open(&self, s: &mut Scene, f: Face, u: f32, o: &Hole) {
        let [low, high] = o.y.map(|y| self.floor + y);
        let (a, b, d) = (u - o.half + 0.055, u + o.half - 0.055, -OUTER / 2.0);
        let inks = [self.coat.trim, self.envelope.map_or(self.coat.trim, |i| i.trim)];
        let (across, rows, halves) = match o.kind {
            Kind::Sash([across, up]) => (across, up, 2),
            Kind::Fixed([across, rows]) => (across, rows, 1),
            Kind::Arched(across) if o.y[1] - o.y[0] < 2.0 || o.y[0] > 0.1 => (across, 1, 2),
            _ => return,
        };
        let tall = (high - low - 0.11) / halves as f32;
        for h in 0..halves {
            let from = low + 0.055 + tall * h as f32;
            if h > 0 {
                member(s, f, [a, b], [from - 0.022, from + 0.022], d, 0.045, inks);
            }
            for k in 1..across {
                let p = a + (b - a) * k as f32 / across as f32;
                member(
                    s,
                    f,
                    [p - 0.011, p + 0.011],
                    [from + 0.022, from + tall - 0.022],
                    d,
                    0.028,
                    inks,
                );
            }
            for k in 1..rows {
                let y = from + tall * k as f32 / rows as f32;
                member(s, f, [a, b], [y - 0.01, y + 0.01], d, 0.024, inks);
            }
        }
    }
}

/// The material that comes nearest to the colour of a door.
fn nearest_of(ink: Ink) -> Mat {
    match ink {
        M(mat) => mat,
        C(rgb) => nearest(rgb),
    }
}
