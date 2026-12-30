//! Bowden Golf Course, 3111 Millerfield Road: the public course of 18 holes that the Works Progress Administration built and that
//! opened in 1940, with its clubhouse of about 1974, the cart shed and the pavilion.
//!
//! The course reaches over more tiles than one model may, so `course` draws it in six parts, of which this parcel has the first.
//! The clubhouse is in the places of `CLUB`, from its north-east corner: `u` goes along its front to the west and `v` in from it to
//! the south. Heights are above the lab's floor. Sources are in `docs/research/bowden-golf-course.md`.

mod club;
pub mod course;
mod ground;
mod holes;
mod rooms;

mod yard;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{
        world::{
            furniture,
            house::Site,
            kit::Model,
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
    address: "Bowden Golf Course, 3111 Millerfield Road",
    evidence: &[
        Evidence {
            what: "The ground of the course, the trees, and the outlines and heights of the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The greens, tees, bunkers, ways, targets and the car park",
            known: Known::Measured,
            from: "Traced on the county's aerial photo of 2025",
        },
        Evidence {
            what: "The par and the length of each hole, and the stones, benches and walls of the Works Progress Administration",
            known: Known::Seen,
            from: "National Register nomination 15000024, with its photos",
        },
        Evidence {
            what: "The outside of the clubhouse, the pavilion and the cart shed",
            known: Known::Seen,
            from: "Photos by the county and by visitors, to 2025",
        },
        Evidence {
            what: "The restaurant: its walls, beams, carpet, tables, counter and the doors behind",
            known: Known::Seen,
            from: "Visitors' photos of October 2025, and one on the county's page",
        },
        Evidence {
            what: "Where the shop, the lobby, the offices and the kitchen are in the clubhouse, and which half has the restaurant",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The tee of the 14th hole, where the stones and benches stand at each tee, and the pins of the day",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(2849.0, -5386.0),
        Vec2::new(2996.0, -5582.0),
        Vec2::new(3033.0, -5555.0),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(2888.0, -5366.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || RUNS.iter().flat_map(Run::doors).collect(),

    tops: || {
        club::masses()
            .into_iter()
            .chain(yard::masses())
            .map(|(plan, _, top)| (plan, top))
            .collect()
    },

    contents: |s| {
        course::signs(course::CLUB).draw(s);
        course::draw(s, course::CLUB);
        MODEL.draw(s);
        for run in RUNS.iter() {
            run.draw(s);
        }
        club::draw(s);

        yard::draw(s);
    },
    ground: |s, tile| {
        yard::paint(s, tile);
        course::paint(s, tile, course::CLUB);
    },
};

pub use ground::{PATCHES, level};

/// The clubhouse, from the north-east corner of its eaves.
static CLUB: LazyLock<Site> = LazyLock::new(|| Site::new(2896.0, -5375.3, 191.1));
static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    club::build(&mut m);

    yard::build(&mut m);
    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| club::runs().into_iter().chain(rooms::runs()).collect());

const FLOOR: f32 = 39.66;
const CREAM: Ink = C(0xe6d9b4);
const WHITE: Ink = C(0xe9e6dc);
const BLOCKS: Ink = C(0xd9cba4);
const BRICK: Ink = C(0xa5603f);
const GREY_GREEN: Ink = C(0x7d8478);
const DARK: Ink = C(0x2b2521);
const FELT: Ink = C(0x77736d);

const OUTSIDE: Side = Side {
    wall: CREAM,
    trim: WHITE,
    kind: Kind::Plain,
    floor: None,
};
fn within(wall: Ink) -> Side {
    Side {
        wall,
        trim: GREY_GREEN,
        kind: Kind::Plain,
        floor: Some(FLOOR),
    }
}

/// A wall between two places `[u, v]`, the left and the right end of its front. An opening is given by its middle along the
/// line that the wall is on: `u` or `v`, whichever changes.
struct Wall2 {
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    thick: f32,
    /// How high its top is at a place.
    top: fn([f32; 2]) -> f32,
    /// Where along it the slope of the top changes.
    bend: Option<f32>,
    foot: f32,
    holes: Vec<([f32; 2], [f32; 2], Fill)>,
}

impl Wall2 {
    fn outer(a: [f32; 2], b: [f32; 2], top: fn([f32; 2]) -> f32, bend: Option<f32>, inside: Ink) -> Self {
        Self {
            a,
            b,
            sides: [OUTSIDE, within(inside)],
            thick: 0.25,
            top,
            bend,
            foot: 38.7,
            holes: vec![],
        }
    }
    fn inner(a: [f32; 2], b: [f32; 2], top: fn([f32; 2]) -> f32, bend: Option<f32>, inks: [Ink; 2]) -> Self {
        Self {
            a,
            b,
            sides: inks.map(within),
            thick: 0.15,
            top,
            bend,
            foot: FLOOR - 0.05,
            holes: vec![],
        }
    }
    fn hole(mut self, middle: f32, wide: f32, y: [f32; 2], fill: Fill) -> Self {
        self.holes.push(([middle, wide], y.map(|y| y + FLOOR), fill));
        self
    }
    fn door(self, middle: f32, id: &'static str, label: &'static str, mat: Mat) -> Self {
        self.hole(
            middle,
            1.12,
            [0.0, 2.08],
            Fill::Door(Leaf {
                id,
                label,
                mat,
                panes: 0,
                back: true,
                left: true,
                open: false,
            }),
        )
    }
    fn open(self, middle: f32, wide: f32) -> Self {
        self.hole(middle, wide, [0.0, 2.15], Fill::Open)
    }
    fn run(self) -> Run {
        let axis = usize::from((self.a[0] - self.b[0]).abs() < 0.01);
        let from = self.a[axis];
        let along = |t: f32| (t - from).abs();
        let holes = self
            .holes
            .iter()
            .map(|([m, w], y, fill)| Hole {
                at: [along(*m) - w / 2.0, along(*m) + w / 2.0],
                y: *y,
                fill: *fill,
            })
            .collect();
        let long = along(self.b[axis]);
        let place = |t: f32| {
            let mut p = self.a;
            p[axis] += if self.b[axis] > from { t } else { -t };
            p
        };
        let mut crown: Vec<[f32; 2]> = [Some(0.0), self.bend.map(along), Some(long)]
            .into_iter()
            .flatten()
            .map(|t| [t, (self.top)(place(t))])
            .collect();
        let high = crown.iter().map(|c| c[1]).fold(f32::MAX, f32::min);
        if crown.iter().all(|c| (c[1] - high).abs() < 0.005) {
            crown.clear();
        }
        let half = self.thick / 2.0;
        Run {
            a: CLUB.at(self.a[0], self.a[1]),
            b: CLUB.at(self.b[0], self.b[1]),
            sides: self.sides,
            thick: [half; 2],
            foot: self.foot,
            high,
            crown,
            lights: vec![],
            base: None,
            holes,
        }
    }
}

fn way(u: f32, v: f32) -> Vec2 {
    CLUB.at(u, v) - CLUB.at(0.0, 0.0)
}
