//! What the buildings have in common: walls with doors and windows, rows of rooms along a hall, floors, ceilings and roofs. A building
//! gives its measures, and gets from them what is drawn and what is felt. Places are `[u, v]`, or `[u, y, v]` with a height.

use super::*;

/// What a room is for, which says what stands in it.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Bed,
    Bath,
    Kitchen,
    Laundry,
    Office,
    Store,
    Living,
    Plain,
    /// No wall to the hall.
    Open,
}

/// A room: its corner at one end of the wall with the door, the way along that wall and the way in from it, its size, and its floor.
pub struct Room {
    pub kind: Kind,
    pub corner: [f32; 2],
    pub along: [f32; 2],
    pub into: [f32; 2],
    pub wide: f32,
    pub deep: f32,
    pub y: f32,
}

/// The end of a building that a gable is over.
#[derive(Clone, Copy)]
pub enum End {
    Front,
    Left,
    Right,
}

/// A slope of a roof: its eave from one end to the other, and its ridge from the other to the one.
type Slope = ([[f32; 3]; 4], [bool; 2]);

/// The wall under a roof's end: the end, where its plane is, its colour, and its corners as places along the wall with heights.
type Gable = (End, f32, Ink, Vec<[f32; 2]>);

pub struct House {
    pub site: Site,
    pub runs: Vec<Run>,
    /// The lower part of walls that has its own colour: which run, its back or its front, the colour, and how high it goes.
    pub dado: Vec<(usize, bool, Ink, f32)>,
    pub floors: Vec<([f32; 4], f32, Mat)>,
    pub ceilings: Vec<([f32; 4], f32)>,
    pub slopes: Vec<Slope>,
    pub gables: Vec<Gable>,
    pub rooms: Vec<Room>,
    pub lights: Vec<([f32; 2], f32, f32)>,
    /// The blocks that stand for it from afar and from above.
    pub tops: Vec<([f32; 4], f32)>,
    pub foot: f32,
    pub doors: usize,
}

pub const INNER: f32 = 0.14;

/// Rooms side by side along a hall. `deep` says that the hall runs in from the front, and `after` that the rooms are at the side of it
/// where `v` (or `u`) is larger. `hall` is the face of the wall to the hall, `far` the inner face of the wall across, and `ends` says
/// which of the two outermost walls belong to it.
pub struct Row {
    pub deep: bool,
    pub after: bool,
    pub hall: f32,
    pub far: f32,
    pub y: [f32; 2],
    pub skins: [Side; 2],
    pub ends: [bool; 2],
}

pub const LEAF: Leaf = Leaf {
    id: "",
    label: "Door",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: false,
    open: false,
};

impl House {
    pub fn new(x: f32, z: f32, angle: f32, foot: f32) -> House {
        House {
            site: Site::new(x, z, angle),
            runs: Vec::new(),
            dado: Vec::new(),
            floors: Vec::new(),
            ceilings: Vec::new(),
            slopes: Vec::new(),
            gables: Vec::new(),
            rooms: Vec::new(),
            lights: Vec::new(),
            tops: Vec::new(),
            foot,
            doors: 0,
        }
    }

    /// A name for the next door. It is made once, as the houses are.
    fn id(&mut self) -> &'static str {
        self.doors += 1;
        format!("home_{:.0}_{}", -self.site.at(0.0, 0.0).x, self.doors).leak()
    }

    pub fn door(&mut self, label: &'static str, mat: Mat, panes: usize, left: bool) -> Fill {
        Fill::Door(Leaf {
            id: self.id(),
            label,
            mat,
            panes,
            left,
            ..LEAF
        })
    }

    pub fn pair(&mut self, label: &'static str, mat: Mat, panes: usize) -> Fill {
        let id = self.id();
        Fill::Pair(
            Leaf {
                id,
                label,
                mat,
                panes,
                ..LEAF
            },
            self.id(),
        )
    }

    /// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that line.
    /// Its openings are given by where they are along `u` or `v`, and by heights over `floor`.
    pub fn wall(
        &mut self,
        [a, b]: [[f32; 2]; 2],
        sides: [Side; 2],
        thick: f32,
        [foot, high, floor]: [f32; 3],
        holes: &[([f32; 2], [f32; 2], Fill)],
    ) -> usize {
        let axis = usize::from(a[0] == b[0]);
        let mut holes: Vec<_> = holes
            .iter()
            .map(|&(ends, y, fill)| {
                let [p, q] = ends.map(|x| (x - a[axis]).abs());
                let more = if matches!(fill, Fill::Door(_)) { 0.075 } else { 0.0 };
                Hole {
                    at: [p.min(q) - more, p.max(q) + more],
                    y: y.map(|y| floor + y),
                    fill,
                }
            })
            .collect();
        holes.sort_by(|p: &Hole, q: &Hole| p.at[0].total_cmp(&q.at[0]));
        let run = Run {
            a: self.site.at(a[0], a[1]),
            b: self.site.at(b[0], b[1]),
            sides,
            thick: [thick / 2.0; 2],
            foot,
            high,
            crown: Vec::new(),
            lights: Vec::new(),
            base: None,
            holes,
        };
        self.runs.push(run);
        self.runs.len() - 1
    }

    /// Lays out rooms along a hall: from and to, what each is for, and the middles of its doors. Without any, a room has one near its
    /// first end; a door at `NAN` is none. It gives the numbers of the walls to the hall.
    pub fn row(&mut self, row: &Row, rooms: &[(f32, f32, Kind, &[f32])]) -> Vec<usize> {
        let Row {
            deep,
            after,
            hall,
            far,
            y: [floor, high],
            skins: [outer, inner],
            ends,
        } = *row;
        let place = |p: f32, q: f32| if deep { [q, p] } else { [p, q] };
        let sign = if after { 1.0 } else { -1.0 };
        let half = INNER / 2.0;
        // As seen from the hall, whether the places along it go from left to right.
        let forward = deep != after;
        let y = [floor - 0.1, high, floor];
        let mut walls = Vec::new();
        for part in rooms.chunk_by(|a, b| (a.2 == Kind::Open) == (b.2 == Kind::Open)) {
            if part[0].2 == Kind::Open {
                continue;
            }
            let mut holes = Vec::new();
            for &(a, _, kind, doors) in part {
                let first = [a + half + 0.69];
                for &d in if doors.is_empty() { &first[..] } else { doors }
                    .iter()
                    .filter(|d| !d.is_nan())
                {
                    let label = match kind {
                        Kind::Bed => "Bedroom",
                        Kind::Bath => "Bathroom",
                        Kind::Kitchen => "Kitchen",
                        Kind::Laundry => "Laundry",
                        Kind::Office => "Office",
                        Kind::Store => "Store",
                        _ => "Door",
                    };
                    holes.push((
                        [d - 0.475, d + 0.475],
                        [0.0, 2.08],
                        self.door(label, Mat::Trim, 0, forward),
                    ));
                }
            }
            let (from, to) = (part[0].0, part[part.len() - 1].1);
            let line = [place(from + 0.02, hall), place(to - 0.02, hall)];
            walls.push(self.wall(
                if forward { line } else { [line[1], line[0]] },
                [outer, inner],
                INNER,
                y,
                &holes,
            ));
        }
        // Between the rooms, and at the ends. A wall beside an open room goes on to the hall.
        for i in 0..=rooms.len() {
            if (i == 0 && !ends[0]) || (i == rooms.len() && !ends[1]) {
                continue;
            }
            let open =
                [i.checked_sub(1), Some(i)].map(|k| k.and_then(|k| rooms.get(k)).is_some_and(|r| r.2 == Kind::Open));
            let p = if i == 0 { rooms[0].0 } else { rooms[i - 1].1 };
            let near = if open[0] || open[1] {
                hall + sign * 0.004
            } else {
                hall + sign * (INNER - 0.045)
            };
            let (a, b) = (near.min(far + sign * 0.045), near.max(far + sign * 0.045));
            // The side towards lower places is its front.
            let sides = [if open[0] { outer } else { inner }, if open[1] { outer } else { inner }];
            let line = if deep {
                [[a, p - half], [b, p - half]]
            } else {
                [[p - half, b], [p - half, a]]
            };
            self.wall(line, sides, INNER, y, &[]);
        }
        for &(a, b, kind, _) in rooms {
            let start = if kind == Kind::Open { hall } else { hall + sign * INNER };
            self.rooms.push(Room {
                kind,
                corner: place(a + half, start),
                along: place(1.0, 0.0),
                into: place(0.0, sign),
                wide: b - a - INNER,
                deep: (far - start).abs(),
                y: floor,
            });
            let middle = place((a + b) / 2.0, (start + far) / 2.0);
            self.lights
                .push((middle, high - 0.35, (b - a).max((far - start).abs())));
        }
        walls
    }

    /// Two slopes that meet over a ridge along the front: from and to, then `[v, y]` of the front eave, the ridge and the back eave.
    pub fn ridge(&mut self, [u0, u1]: [f32; 2], [front, top, back]: [[f32; 2]; 3], [left, right]: [bool; 2]) {
        let p = |u: f32, [v, y]: [f32; 2]| [u, y, v];
        self.slopes
            .push(([p(u0, front), p(u1, front), p(u1, top), p(u0, top)], [left, right]));
        self.slopes
            .push(([p(u1, back), p(u0, back), p(u0, top), p(u1, top)], [right, left]));
    }

    /// A gable that juts out to the front: its eaves, where it ends, where its eaves and its ridge run into the roof behind, and its
    /// heights.
    pub fn jut(&mut self, [u0, u1]: [f32; 2], front: f32, [eave, ridge]: [f32; 2], [low, high]: [f32; 2]) {
        let u = (u0 + u1) / 2.0;
        self.slopes.push((
            [[u0, low, eave], [u0, low, front], [u, high, front], [u, high, ridge]],
            [false, true],
        ));
        self.slopes.push((
            [[u1, low, front], [u1, low, eave], [u, high, ridge], [u, high, front]],
            [true, false],
        ));
    }

    pub fn doors(&self) -> Vec<Door> {
        self.runs.iter().flat_map(Run::doors).collect()
    }

    pub fn build(&self, m: &mut Model) {
        for &(r, y, mat) in &self.floors {
            m.floor(area(&self.site, r), y, 0.2, mat, Mat::Trim);
        }
        for &([u, v], y, size) in &self.lights {
            m.light(
                self.site.at(u, v),
                y,
                (2_600.0 * size * size).clamp(9_000.0, 40_000.0),
                (size * 1.1).clamp(4.5, 9.0),
            );
        }
        for run in &self.runs {
            run.build(m);
        }
    }

    pub fn draw(&self, s: &mut Scene) {
        for run in &self.runs {
            run.draw(s);
        }
        let site = &self.site;
        for &(k, back, ink, high) in &self.dado {
            let run = &self.runs[k];
            let f = if back { run.back() } else { run.front() };
            let floor = run.sides[usize::from(back)].floor.unwrap_or(run.foot);
            let long = run.length();
            let mut ways: Vec<[f32; 2]> = run
                .holes
                .iter()
                .filter(|h| h.y[0] < floor + high)
                .map(|h| if back { [long - h.at[1], long - h.at[0]] } else { h.at })
                .collect();
            ways.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut from = -0.06f32;
            for [p, q] in ways.into_iter().chain([[long + 0.14, 0.0]]) {
                let ends = [(from + 0.08).max(0.03), (p - 0.08).min(long - 0.03)];
                if ends[1] - ends[0] > 0.05 {
                    slab(s, ink, f, ends, [floor + 0.13, floor + high], [-0.01, 0.016]);
                    slab(s, WHITE, f, ends, [floor + high, floor + high + 0.07], [-0.01, 0.034]);
                }
                from = q;
            }
        }
        for &([u0, v0, u1, v1], y) in &self.ceilings {
            site.level(s, WHITE, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y - 0.004, false);
        }
        let mut dice = Dice(self.foot.to_bits() % 9973 + 5);
        for &(slope, ends) in &self.slopes {
            shingles(s, slope.map(|[u, y, v]| site.p3(u, y, v)), &COVER, ends, &mut dice);
        }
        for (end, at, ink, corners) in &self.gables {
            let deep = matches!(end, End::Left | End::Right);
            let points: Vec<_> = corners
                .iter()
                .map(|&[p, y]| if deep { site.p3(*at, y, p) } else { site.p3(p, y, *at) })
                .collect();
            let out = match end {
                End::Front => Vec2::new(0.0, -1.0),
                End::Left => Vec2::new(-1.0, 0.0),
                End::Right => Vec2::X,
            };
            let out = site.turned(out) * 500.0;
            sheet3(s, *ink, &points, points[0] + out);
            sheet3(s, WHITE, &points, points[0] - out);
        }
    }
}
