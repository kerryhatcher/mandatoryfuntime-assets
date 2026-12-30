//! The Davis-Guttenberger-Rankin House, 134 Buford Place: a wooden house with an eight-sided bay, a tower with a
//! mansard cap, and a porch with pierced brackets.
//!
//! The house is turned to the block, so it has its own frame: `u` is to the right as seen from Buford Place, and `v`
//! is the way in, both in metres. Heights are above the lab's floor, 103.0 m above sea level. It can't be walked into,
//! but its porch can be walked on. Sources are in `docs/research/davis-guttenberger-rankin-house.md`.

mod porch;
mod roof;

mod walls;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::{Frame, Model},
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "134 Buford Pl",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, tower and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m. Trees hide some of the west side",
        },
        Evidence {
            what: "Front, porch, tower, windows and colours",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Davis-Guttenberger-Rankin House.JPG",
        },
        Evidence {
            what: "Porch from inside, front door, left side and the back",
            known: Known::Seen,
            from: "Photos of the early 1970s in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The right side, and windows at the back that a tree hides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-3008.0, 855.5),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        porch::draw(s);
        roof::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(at(u, v), r * 0.8), Vec3::new(r, r * 1.2, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &plan([-9.0, -9.0, 9.0, 5.0]), 1);
        s.lay(tile, Mat::RedPaver, &plan(WALK), 2);
    },
};

const BLUE: Ink = C(0xa3bdbd);
const LINE: Ink = C(0x8ba5a6);
const CREAM: Ink = C(0xdedac3);
const SHADE: Ink = C(0xc6c2ab);
const SHUTTER: Ink = C(0x2f4652);
const SHINGLE: Ink = C(0x45434a);
const BRICK: Ink = C(0x7f3d32);

const FOOT: f32 = 48.4;
const FLOOR: f32 = 50.4;
/// The eaves of the bay, the wing behind it, and the tower.
const EAVES: f32 = 57.95;
const TOWER_TOP: f32 = 60.9;
const TOWER: [f32; 4] = [-0.15, 6.9, 3.15, 10.2];
/// The wall of the bay, from the back on the left round to the tower.
const BAY: [[f32; 2]; 5] = [[-5.4, 12.0], [-5.4, 6.5], [-3.95, 5.1], [-1.85, 5.1], [-0.15, 6.75]];
/// The room at the right of the porch. Its corner is cut.
const ROOM: [[f32; 2]; 5] = [[3.15, 7.7], [6.9, 7.7], [8.4, 9.2], [8.4, 12.0], [3.15, 12.0]];
const WING: [f32; 4] = [-6.1, 12.0, 9.0, 17.1];
const LEAN: [f32; 4] = [-0.9, 17.1, 8.6, 19.3];
const KITCHEN: [f32; 4] = [-5.5, 17.1, -0.9, 26.7];

const MIDDLE: f32 = 0.98;
const WALK: [f32; 4] = [-0.3, -9.0, 2.2, 0.1];
const BUSHES: [[f32; 3]; 5] = [
    [-3.6, 1.4, 0.8],
    [-5.6, 2.3, 0.55],
    [3.7, 1.7, 0.6],
    [5.0, 3.0, 0.6],
    [6.6, 5.2, 0.7],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-2998.0, 848.0),
    u: Vec2::new(-0.642_788, -0.766_044),
    v: Vec2::new(-0.766_044, 0.642_788),
};

fn at(u: f32, v: f32) -> Vec2 {
    FRAME.at(u, v)
}
fn p3(u: f32, y: f32, v: f32) -> Vec3 {
    let p = at(u, v);
    Vec3::new(p.x, y, p.y)
}
/// The outline of `[u0, v0, u1, v1]`.
fn plan(r: [f32; 4]) -> Vec<[f32; 2]> {
    FRAME.rect(r)
}
fn level(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}
/// A direction in the house's frame.
fn turned(way: Vec2) -> Vec3 {
    level(FRAME.u * way.x + FRAME.v * way.y)
}
fn cuboid(s: &mut Scene, paint: Ink, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], [v0, v1]: [f32; 2]) {
    block(
        s,
        paint,
        p3((u0 + u1) / 2.0, (y0 + y1) / 2.0, (v0 + v1) / 2.0),
        level(FRAME.u),
        Vec3::new(u1 - u0, y1 - y0, v1 - v0),
    );
}
fn facing(v: f32) -> Face {
    Face::new(p3(0.0, 0.0, v), -level(FRAME.v))
}
/// Its own `u` is `-u`.
fn behind(v: f32) -> Face {
    Face::new(p3(0.0, 0.0, v), level(FRAME.v))
}
/// Its own `u` is `v`.
fn right(u: f32) -> Face {
    Face::new(p3(u, 0.0, 0.0), level(FRAME.u))
}
/// Its own `u` is `-v`.
fn left(u: f32) -> Face {
    Face::new(p3(u, 0.0, 0.0), -level(FRAME.u))
}
/// The face over a line that goes from left to right as seen from outside, and half its length.
fn between(a: [f32; 2], b: [f32; 2]) -> (Face, f32) {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let (d, middle) = ((b - a).normalize(), (a + b) / 2.0);
    (
        Face::new(p3(middle.x, 0.0, middle.y), turned(Vec2::new(d.y, -d.x))),
        a.distance(b) / 2.0,
    )
}

/// A line that goes from left to right as seen from outside, moved out by so much.
fn offset(line: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let way = |i: usize| {
        let d = (Vec2::from(line[i + 1]) - Vec2::from(line[i])).normalize();
        Vec2::new(d.y, -d.x)
    };
    (0..line.len())
        .map(|i| {
            let a = way(i.min(line.len() - 2));
            let b = way(i.saturating_sub(1).min(line.len() - 2));
            let mid = (a + b).normalize();
            (Vec2::from(line[i]) + mid * by / mid.dot(a)).to_array()
        })
        .collect()
}

/// A moulding that runs along a line, between two distances out from it.
fn run(s: &mut Scene, paint: Ink, line: &[[f32; 2]], [near, far]: [f32; 2], [low, high]: [f32; 2]) {
    let (a, b) = (offset(line, near), offset(line, far));
    let at = |p: [f32; 2], y: f32| p3(p[0], y, p[1]);
    for i in 1..line.len() {
        let j = i - 1;
        let middle = at(line[i], low).lerp(at(line[j], low), 0.5);
        let out = (at(b[i], low) + at(b[j], low) - at(a[i], low) - at(a[j], low)).normalize() * 500.0;
        sheet3(
            s,
            paint,
            &[at(b[j], low), at(b[i], low), at(b[i], high), at(b[j], high)],
            middle + out,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], low), at(a[i], low), at(a[i], high), at(a[j], high)],
            middle - out,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], high), at(a[i], high), at(b[i], high), at(b[j], high)],
            middle + Vec3::Y * 500.0,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], low), at(a[i], low), at(b[i], low), at(b[j], low)],
            middle - Vec3::Y * 500.0,
        );
    }
}

/// The floor of the porch, in two parts that go in under the house.
fn decks() -> [Vec<[f32; 2]>; 2] {
    [
        FRAME.outline(&[[-5.75, 6.5], [-5.75, 4.88], [-3.66, 2.75], [-2.9, 2.75], [-2.9, 6.5]]),
        FRAME.outline(&[[-2.9, 2.75], [2.66, 2.75], [4.75, 4.84], [4.75, 7.7], [-2.9, 7.7]]),
    ]
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, top: f32| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall: BLUE,
        look: Look::Blank,
    };
    let mut bay = BAY.to_vec();
    bay.push([-0.15, 12.0]);
    vec![
        block(FRAME.outline(&bay), EAVES),
        block(plan(TOWER), TOWER_TOP),
        block(FRAME.outline(&ROOM), 54.1),
        block(plan(WING), EAVES),
        block(plan(LEAN), 53.6),
        block(plan(KITCHEN), 54.2),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in decks() {
        m.floor(deck.clone(), FLOOR, 0.12, Mat::Concrete, Mat::Trim);
        m.solid(Mat::RedBrick, deck, FOOT, FLOOR - 0.12);
    }
    let (foot, head) = (at(MIDDLE, 0.0), at(MIDDLE, 2.75));
    steps(&mut m, foot, head, 2.8, [map::ground(foot), FLOOR], Mat::RedBrick);
    // Brick blocks at both sides of the steps, in two heights.
    for u in [MIDDLE - 1.62, MIDDLE + 1.62] {
        m.solid(Mat::RedBrick, plan([u - 0.22, 0.5, u + 0.22, 1.7]), FOOT, 49.95);
        m.solid(Mat::RedBrick, plan([u - 0.22, 1.7, u + 0.22, 2.75]), FOOT, FLOOR + 0.02);
    }
    m
});
