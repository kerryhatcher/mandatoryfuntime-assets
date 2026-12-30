//! The Holt-Peeler-Snow House, 1129 Georgia Avenue: a white Greek Revival house of about 1840, with fluted columns
//! across the front, round a curved corner and down the right side, and horseshoe steps.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its portico can be walked on. Sources are
//! in `docs/research/holt-peeler-snow-house.md`.

mod grounds;
mod portico;
mod roof;
mod stairs;

mod walls;

use std::{borrow::Cow, f32::consts::FRAC_PI_2, sync::LazyLock};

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
    numbers: &["Q074-0001"],
    address: "1129 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Tennis court, yard, brick walk and lawn",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Trees of the lot",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Height of the fence of the court",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Outline, eaves, hipped roof, curved corner and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, portico, horseshoe steps, left side and colours",
            known: Known::Seen,
            from: "A photo on Wikimedia Commons, and three of about 1970 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of columns, windows, doors, steps and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The right side behind the columns, and the back",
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
    at: Vec2::new(-892.0, 168.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        portico::draw(s);
        stairs::draw(s);
        roof::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
        grounds::GROUNDS.draw(s, &Model::default());
    },
    ground: |s, tile| {
        grounds::GROUNDS.ground(s, tile);
        for r in WALKS {
            s.lay(tile, Mat::RedPaver, &plan(r), 2);
        }
    },
};

const WHITE: Ink = C(0xe6e2d8);
const SHADE: Ink = C(0xcfcabe);
const LINE: Ink = C(0xc2bdb1);
const SHUTTER: Ink = C(0x232b29);
const IRON: Ink = C(0x25282a);
const BRICK: Ink = C(0xa35137);
const STUCCO: Ink = C(0xb9b2a4);

const FOOT: f32 = 37.2;
const FLOOR: f32 = 40.65;
/// The top of the columns, and of the cornice.
const CAPS: f32 = 47.4;
const EAVES: f32 = 49.1;
const MIDDLE: f32 = -0.35;
/// The house inside its columns, and the two wings behind with a narrow gap between them.
const HOUSE: [f32; 4] = [-8.05, 2.4, 7.4, 14.4];
const WINGS: [[f32; 4]; 2] = [[-8.05, 14.4, -1.4, 17.9], [-0.5, 14.4, 7.4, 17.9]];
const GAP: [f32; 4] = [-1.4, 14.4, -0.5, 17.3];
/// The front of the floor of the portico, and the middle of the curve at its corner.
const EDGE: f32 = -1.1;
const HUB: [f32; 2] = [6.9, 2.4];
/// How far the edge of the floor is from the middle of the curve. The columns stand 0.4 in.
const CURVE: f32 = 3.5;
const BACK: f32 = 14.4;

const WALKS: [[f32; 4]; 2] = [[-1.4, -10.4, 0.7, -5.3], [-1.4, -26.0, 0.7, -11.6]];
const URNS: [[f32; 2]; 2] = [[-2.4, -8.6], [1.7, -8.6]];
const BUSHES: [[f32; 3]; 14] = [
    [-1.7, -4.3, 0.5],
    [-0.85, -4.45, 0.5],
    [0.15, -4.45, 0.5],
    [1.0, -4.3, 0.5],
    [-5.6, -2.4, 0.75],
    [-7.0, -2.0, 0.7],
    [-8.3, -1.9, 0.75],
    [4.9, -2.4, 0.75],
    [6.3, -2.0, 0.7],
    [7.7, -1.9, 0.7],
    [9.2, -1.1, 0.75],
    [-9.0, 4.0, 0.7],
    [-9.0, 9.5, 0.65],
    [11.3, 6.0, 0.7],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-889.2, 176.0),
    u: Vec2::new(0.959_314, -0.282_341),
    v: Vec2::new(-0.282_341, -0.959_314),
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

/// A quarter of a circle about the middle of the curve, from the front round to the right side.
fn curve(r: f32) -> impl Iterator<Item = [f32; 2]> {
    const PARTS: usize = 12;
    (0..=PARTS).map(move |i| {
        let a = FRAC_PI_2 * i as f32 / PARTS as f32;
        [HUB[0] + r * a.sin(), HUB[1] - r * a.cos()]
    })
}

/// The floor of the portico, in three parts: along the front, the curve, and along the right side.
fn decks() -> [Vec<[f32; 2]>; 3] {
    let corner: Vec<_> = [HUB].into_iter().chain(curve(CURVE)).collect();
    [
        plan([HOUSE[0] - 0.35, EDGE, HUB[0], HOUSE[1]]),
        FRAME.outline(&corner),
        plan([HOUSE[2], HOUSE[1], HUB[0] + CURVE, BACK]),
    ]
}

/// The line through the middle of the columns, from the back on the left round to the back on the right.
fn colonnade() -> Vec<[f32; 2]> {
    let r = CURVE - 0.4;
    [[HOUSE[0], BACK], [HOUSE[0], HUB[1] - r]]
        .into_iter()
        .chain(curve(r))
        .chain([[HUB[0] + r, BACK]])
        .collect()
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |r: [f32; 4], top: f32| Block {
        plan: Cow::Owned(plan(r)),
        foot: FOOT,
        top,
        wall: WHITE,
        look: Look::Blank,
    };
    vec![
        block(HOUSE, EAVES - 0.1),
        block(WINGS[0], 48.2),
        block(WINGS[1], 48.2),
        block(GAP, 46.6),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in decks() {
        m.floor(deck.clone(), FLOOR, 0.12, Mat::Trim, Mat::Trim);
        m.solid(Mat::Trim, deck, FOOT, FLOOR - 0.12);
    }
    let landing = plan(stairs::LANDING);
    m.floor(landing.clone(), FLOOR, 0.14, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::Concrete, landing, FOOT, FLOOR - 0.14);
    for (tread, y) in stairs::treads() {
        m.floor(tread.clone(), y, 0.14, Mat::Concrete, Mat::Concrete);
        m.solid(Mat::Concrete, tread, FOOT, y - 0.14);
    }
    let (foot, head) = (at(MIDDLE, -11.6), at(MIDDLE, -10.4));
    steps(
        &mut m,
        foot,
        head,
        2.1,
        [map::ground(foot) + 0.05, map::ground(head) + 0.05],
        Mat::RedBrick,
    );
    m
});
