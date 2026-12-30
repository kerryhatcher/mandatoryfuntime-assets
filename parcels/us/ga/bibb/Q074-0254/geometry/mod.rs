//! The Hatcher-Groover-Schwartz House, 1144 Georgia Avenue: red brick under steep slate roofs, with a pavilion at one
//! corner and a porch of black ironwork round the other.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/hatcher-groover-schwartz-house.md`.

mod grounds;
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
    numbers: &["Q074-0254"],
    address: "1144 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Garden, brick yard and trees",
            known: Known::Seen,
            from: "County aerial photo of 2025; Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Outline, eaves, roofs, pavilion and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, left side, porch, windows, bands of stone and patterned slate",
            known: Known::Seen,
            from: "Photos of about 1970 in the National Register nomination",
        },
        Evidence {
            what: "Colours: the photos are black and white. Only the roofs are seen from above",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors, ironwork and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The right side, and most of the back with its open porch",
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
    at: Vec2::new(-885.0, 236.0),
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
            s.mat(Mat::DarkLeaf).tuft(up(at(u, v), r * 0.6), Vec3::new(r, r, r));
        }
        MODEL.draw(s);
        grounds::GROUNDS.draw(s, &Model::default());
    },
    ground: |s, tile| {
        grounds::GROUNDS.ground(s, tile);
        s.lay(tile, Mat::Concrete, &plan(WALK), 2);
    },
};

const BRICK: Ink = C(0x8a4636);
const STONE: Ink = C(0xcdc5b3);
const CREAM: Ink = C(0xd9d2c0);
const SHUTTER: Ink = C(0x27332e);
const IRON: Ink = C(0x24282b);
const WHITE: Ink = C(0xdedcd4);

const FOOT: f32 = 28.5;
const FLOOR: f32 = 35.55;
const EAVES: f32 = 44.4;

/// The walls from the back of the gable at the left, round the front, to the back of the gable at the right.
const OUTLINE: [[f32; 2]; 12] = [
    [-6.9, 13.5],
    [-6.9, 7.0],
    [-4.2, 7.0],
    [-4.2, 2.1],
    [2.0, 2.1],
    [2.0, 1.582],
    [3.582, 0.0],
    [5.818, 0.0],
    [7.4, 1.582],
    [7.4, 7.0],
    [9.3, 7.0],
    [9.3, 13.5],
];
/// The middle of the pavilion, which is half of an octagon, and how far its walls are from it.
const HUB: [f32; 2] = [4.7, 2.7];
const WING: [f32; 4] = [-6.9, 7.0, 9.3, 13.5];
/// The low parts behind.
const LOW: [f32; 4] = [-6.0, 13.5, 9.3, 18.6];
const KITCHEN: [f32; 4] = [-6.0, 18.6, 1.0, 24.2];
const STAIR: [f32; 4] = [1.0, 21.4, 2.7, 24.4];

const FRONT_DECK: [f32; 4] = [-6.4, 0.05, 3.45, 2.1];
const SIDE_DECK: [f32; 4] = [-6.4, 2.1, -4.2, 7.0];
/// A small landing at the side door.
const STOOP: [f32; 4] = [7.4, 4.9, 8.7, 6.4];
const WALK: [f32; 4] = [-0.2, -5.0, 1.4, -0.9];
const BUSHES: [[f32; 3]; 10] = [
    [-7.3, 0.6, 0.65],
    [-6.6, -0.7, 0.65],
    [-5.4, -0.9, 0.7],
    [-4.2, -0.9, 0.65],
    [-3.0, -0.9, 0.65],
    [-1.9, -0.9, 0.6],
    [2.75, -0.9, 0.6],
    [4.0, -0.95, 0.6],
    [5.3, -0.95, 0.65],
    [6.7, -0.3, 0.6],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-890.0, 228.0),
    u: Vec2::new(-0.843_391, 0.537_3),
    v: Vec2::new(0.537_3, 0.843_391),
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

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, top: f32, wall: Ink| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    };
    let pavilion = FRAME.outline(&[
        [2.0, 2.1],
        [2.0, 1.582],
        [3.582, 0.0],
        [5.818, 0.0],
        [7.4, 1.582],
        [7.4, 2.1],
    ]);
    let top = EAVES - 0.1;
    vec![
        block(plan(WING), top, BRICK),
        block(plan([-4.2, 2.1, 7.4, 7.0]), top, BRICK),
        block(pavilion, top, BRICK),
        block(plan(LOW), 39.6, BRICK),
        block(plan(KITCHEN), 39.1, WHITE),
        block(plan(STAIR), 35.7, WHITE),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in [FRONT_DECK, SIDE_DECK, STOOP] {
        m.floor(plan(deck), FLOOR, 0.1, Mat::Concrete, Mat::Concrete);
        m.solid(Mat::RedBrick, plan(deck), FOOT, FLOOR - 0.1);
    }
    for (foot, head, wide) in [
        (at(0.6, -1.0), at(0.6, FRONT_DECK[1]), 1.5),
        (at(8.05, 3.9), at(8.05, STOOP[1]), 1.1),
    ] {
        steps(&mut m, foot, head, wide, [map::ground(foot), FLOOR], Mat::Concrete);
    }
    m
});
