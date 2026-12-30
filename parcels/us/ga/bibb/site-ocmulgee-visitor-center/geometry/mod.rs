//! The visitor center of Ocmulgee Mounds National Historical Park, 1207 Emery Highway: a white building of 1938 to 1951 with a
//! rotunda of two storeys, a terrace round it, and wings behind it that have a floor for the staff below.
//!
//! All of it is in the places of `HALL`, from the middle of the rotunda: `u` goes along the building to its front,
//! which the park calls its east and which looks south-east, and `v` to what it calls the north. Heights are above the lab's floor. Sources are in `docs/research/ocmulgee-mounds.md`.

mod below;
mod grounds;
mod rooms;
mod rotunda;
mod shell;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            furniture,
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::{Fill, Hole, Kind, Leaf, Run, Side},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Ocmulgee Mounds visitor center, 1207 Emery Highway",
    evidence: &[
        Evidence {
            what: "Where the rooms, doors, stairs and windows are, and how large",
            known: Known::Measured,
            from: "The plans of 1950 and the sizes of each room in the National Park Service's Historic Structure Report of 2008",
        },
        Evidence {
            what: "Where the building stands, the heights of its roofs and of the ground round it, the walks and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The outside, the terrace, and the look of the rooms",
            known: Known::Seen,
            from: "Photos of 2008 in the Historic Structure Report and later ones on Wikimedia Commons",
        },
        Evidence {
            what: "What stands where in the museum hall, the furniture of the rooms for the staff, and the floor heights below",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1552.0, -1764.0),
    open_ground: false,

    cellars: || shell::cuts().into_iter().map(|(plan, y)| (plan, y - 0.05)).collect(),
    doors: || RUNS.iter().flat_map(Run::doors).collect(),

    tops: || shell::masses().into_iter().map(|(plan, _, top)| (plan, top)).collect(),

    contents: |s| {
        MODEL.draw(s);
        for run in RUNS.iter() {
            run.draw(s);
        }
        for arc in ARCS.iter() {
            arc.draw(s);
        }
        shell::draw(s);
        rotunda::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::{board, level};

static HALL: LazyLock<Site> = LazyLock::new(|| Site::new(1571.57, -1766.22, 2.82));
static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    shell::build(&mut m);
    rotunda::build(&mut m);

    grounds::build(&mut m);
    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    shell::runs()
        .into_iter()
        .chain(rotunda::runs())
        .chain(rooms::runs())
        .chain(below::runs())
        .collect()
});
static ARCS: LazyLock<Vec<Arc>> = LazyLock::new(|| shell::arcs().into_iter().chain(rotunda::arcs()).collect());

/// The floors: that of the staff, the public one, and the terrace.
const LOW: f32 = 6.1;
const MAIN: f32 = 9.3;
const TERRACE: f32 = 9.28;
/// Where the walls of the lower storey end.
const SPLIT: f32 = 9.0;

const WHITE: Ink = C(0xece8dc);
const PLASTER: Ink = C(0xe9e4d2);
const RED: Ink = C(0xc4452c);
const ALU: Ink = C(0xc4c7c6);
const GREY: Ink = C(0x8f9090);

const CARPET: Ink = C(0x5b4c48);

const DARK: Ink = C(0x2a2724);
const BLOCK: Ink = C(0xd3ddd0);

/// A wall that is seen from outside at the front and from a floor at the back.
const OUTSIDE: Side = Side {
    wall: WHITE,
    trim: ALU,
    kind: Kind::Plain,
    floor: None,
};
fn within(wall: Ink, floor: f32) -> Side {
    Side {
        wall,
        trim: C(0x7a4a36),
        kind: Kind::Plain,
        floor: Some(floor),
    }
}

/// A wall between two places `[u, v]`, the left and the right end of its front. Its holes are by the middle of each along the
/// line that the wall is on: `u` or `v`, whichever changes.
struct Wall2 {
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    thick: f32,
    y: [f32; 2],
    holes: Vec<([f32; 2], [f32; 2], Fill)>,
    /// How far it stands out from its line, so that the edges of the floors are inside it.
    proud: f32,
}

impl Wall2 {
    fn new(a: [f32; 2], b: [f32; 2], sides: [Side; 2], thick: f32, y: [f32; 2]) -> Self {
        Self {
            a,
            b,
            sides,
            thick,
            y,
            holes: vec![],
            proud: 0.0,
        }
    }
    /// The outer walls of the main floor.
    fn main(a: [f32; 2], b: [f32; 2], high: f32) -> Self {
        Self {
            proud: 0.03,
            ..Self::new(a, b, [OUTSIDE, within(PLASTER, MAIN)], 0.35, [SPLIT, high])
        }
    }
    /// The outer walls of the lower floor.
    fn low(a: [f32; 2], b: [f32; 2]) -> Self {
        Self {
            proud: 0.03,
            ..Self::new(a, b, [OUTSIDE, within(PLASTER, LOW)], 0.35, [LOW - 0.5, SPLIT])
        }
    }
    /// A wall between two rooms, up to a ceiling that hides its top.
    fn inner(a: [f32; 2], b: [f32; 2], floor: f32, high: f32) -> Self {
        Self::new(a, b, [within(PLASTER, floor); 2], 0.14, [floor - 0.05, high])
    }
    fn proud(self) -> Self {
        Self { proud: 0.03, ..self }
    }
    fn hole(mut self, middle: f32, wide: f32, y: [f32; 2], fill: Fill) -> Self {
        self.holes.push(([middle, wide], y, fill));
        self
    }
    fn door(self, middle: f32, floor: f32, id: &'static str, label: &'static str) -> Self {
        self.hole(
            middle,
            1.12,
            [floor, floor + 2.1],
            Fill::Door(Leaf {
                id,
                label,
                mat: Mat::Pine,
                panes: 0,
                back: true,
                left: true,
                open: false,
            }),
        )
    }
    fn open(self, middle: f32, wide: f32, floor: f32, high: f32) -> Self {
        self.hole(middle, wide, [floor, floor + high], Fill::Open)
    }
    /// Windows of four long panes one over the other, in groups.
    fn window(self, middle: f32, wide: f32, foot: f32, count: usize) -> Self {
        self.hole(middle, wide, [foot, foot + 1.27], Fill::Glass(count))
    }
    fn run(self) -> Run {
        let axis = usize::from((self.a[0] - self.b[0]).abs() < 0.01);
        let from = self.a[axis];
        let holes = self.holes.iter().map(|([m, w], y, fill)| {
            let at = (m - from).abs() + self.proud;
            Hole {
                at: [at - w / 2.0, at + w / 2.0],
                y: *y,
                fill: *fill,
            }
        });
        let half = self.thick / 2.0;
        let (a, b) = (Vec2::from(self.a), Vec2::from(self.b));
        let along = (b - a).normalize() * self.proud;
        let out = vec2(along.y, -along.x);
        let (a, b) = (a - along + out, b + along + out);
        Run {
            a: HALL.at(a.x, a.y),
            b: HALL.at(b.x, b.y),
            sides: self.sides,
            thick: [half, half],
            foot: self.y[0],
            high: self.y[1],
            crown: vec![],
            lights: vec![],
            base: None,
            holes: holes.collect(),
        }
    }
}

/// A wall that bends round a corner: its middle, its inner and outer radius, and from and to which angle, where 90 is north.
struct Arc {
    at: [f32; 2],
    r: [f32; 2],
    turn: [f32; 2],
    y: [f32; 2],
    /// The colours of its inside, its outside and its top.
    ink: [Ink; 3],
}

const BENDS: usize = 9;

impl Arc {
    fn place(&self, r: f32, t: f32) -> [f32; 2] {
        let a = (self.turn[0] + (self.turn[1] - self.turn[0]) * t).to_radians();
        [self.at[0] + r * a.cos(), self.at[1] + r * a.sin()]
    }
    fn line(&self, r: f32) -> Vec<[f32; 2]> {
        (0..=BENDS).map(|i| self.place(r, i as f32 / BENDS as f32)).collect()
    }

    fn draw(&self, s: &mut Scene) {
        let [low, high] = self.y;
        self.band(s, self.ink[1], self.r[1], [low, high], true);
        self.band(s, self.ink[0], self.r[0], [low, high], false);
        let [a, b] = self.r.map(|r| self.line(r));
        for i in 0..BENDS {
            HALL.level(s, self.ink[2], &[a[i], b[i], b[i + 1], a[i + 1]], high, true);
        }
    }
    /// A strip of it at a radius, seen from outside or from inside.
    fn band(&self, s: &mut Scene, ink: Ink, r: f32, [low, high]: [f32; 2], out: bool) {
        for (i, w) in self.line(r).windows(2).enumerate() {
            let m = self.place(r + if out { 9.0 } else { -9.0 }, (i as f32 + 0.5) / BENDS as f32);
            let [p, q] = [w[0], w[1]].map(|[u, v]| (HALL.p3(u, low, v), HALL.p3(u, high, v)));
            sheet3(s, ink, &[p.0, q.0, q.1, p.1], HALL.p3(m[0], (low + high) / 2.0, m[1]));
        }
    }
}

/// The face over a line that goes from left to right as seen from outside, with `u` from its left end, and its length.
fn edge(a: [f32; 2], b: [f32; 2]) -> (Face, f32) {
    let (f, half) = HALL.between(a, b);
    (f.moved(-half, 0.0, 0.0), half * 2.0)
}

/// A box in the way.
fn boxed(m: &mut Model, mat: Mat, plan: [f32; 4], y: [f32; 2]) {
    m.solid(mat, HALL.plan(plan), y[0], y[1]);
}

/// What covers a floor.
#[derive(Clone, Copy)]
enum Cover {
    Tile,
    Carpet,
    Pale,
    Bare,
}

/// Glass blocks in rows on a face.
fn blocks(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], d: f32) {
    slab(s, BLOCK, f, [a, b], [low, high], [d - 0.03, d]);
    let [n, m] = [(b - a) / 0.2, (high - low) / 0.2].map(|n| n.round().max(1.0) as usize);
    for i in 0..=n {
        let u = a + (b - a) * i as f32 / n as f32;
        slab(
            s,
            C(0x8d988e),
            f,
            [u - 0.011, u + 0.011],
            [low, high],
            [d - 0.01, d + 0.014],
        );
    }
    for i in 0..=m {
        let y = low + (high - low) * i as f32 / m as f32;
        slab(s, C(0x8d988e), f, [a, b], [y - 0.011, y + 0.011], [d - 0.01, d + 0.026]);
    }
}
