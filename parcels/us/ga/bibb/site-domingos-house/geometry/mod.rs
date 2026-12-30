//! The Domingos House, 1261 Jefferson Terrace: a white Greek Revival house of 1842 on a terrace over the street, with
//! six fluted Doric columns two stories tall.
//!
//! The house is turned to the block, so it has its own frame: `u` is to the right as seen from the street, and `v` is
//! the way in, both in metres. Heights are above the lab's floor, 103.0 m above sea level. It can't be walked into, but
//! its portico can be walked on. Sources are in `docs/research/domingos-house.md`.

mod portico;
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
            outdoors::{self, handrail, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "1261 Jefferson Ter",
    evidence: &[
        Evidence {
            what: "Outline, eaves, roofs, terrace and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, columns, balcony, urns, steps, hedges and colours",
            known: Known::Seen,
            from: "Two photos on Wikimedia Commons, one of them from 2018",
        },
        Evidence {
            what: "Back wall and its windows upstairs",
            known: Known::Seen,
            from: "Photos of about 1970 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Both sides, and the walls of the low wings at the back",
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
    at: Vec2::new(-1067.0, 278.4),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        portico::draw(s);
        roof::draw(s);
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &plan([-12.0, -13.0, 13.0, 3.0]), 1);
        for r in WALKS {
            s.lay(tile, Mat::Concrete, &plan(r), 2);
        }
    },
};

const WHITE: Ink = C(0xe9e7e0);
const SHADE: Ink = C(0xd3d1c9);
const LINE: Ink = C(0xcfcdc5);
const BLACK: Ink = C(0x1f2224);
const TIN: Ink = C(0xcfcbbf);

const FOOT: f32 = 37.6;
const FLOOR: f32 = 39.35;
/// The top of the columns, and of the cornice.
const CAPS: f32 = 46.2;
const EAVES: f32 = 48.2;
const MIDDLE: f32 = -0.7;
/// The main house, without the portico.
const HOUSE: [f32; 4] = [-8.6, 5.6, 7.2, 17.75];
const DECK: [f32; 4] = [-8.85, 2.25, 7.45, 5.6];
/// The low wings behind it: across the back, at the right, and the long one at the left.
const REAR: [f32; 4] = [-4.7, 17.75, 6.8, 24.2];
const EAST: [f32; 4] = [6.8, 17.2, 12.0, 22.9];
const LONG: [f32; 4] = [-12.5, 17.3, -4.7, 30.6];

const WALKS: [[f32; 4]; 2] = [[-1.7, -7.5, 0.3, 0.6], [-1.7, -16.0, 0.3, -13.6]];

static FRAME: Frame = Frame {
    origin: Vec2::new(-1064.0, 288.0),
    u: Vec2::new(0.971_549, -0.236_838),
    v: Vec2::new(-0.236_838, -0.971_549),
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
        block(REAR, 43.6),
        block(EAST, 43.6),
        block(LONG, 43.75),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(plan(DECK), FLOOR, 0.12, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::Trim, plan(DECK), FOOT, FLOOR - 0.12);
    let (foot, head) = (at(MIDDLE, 0.6), at(MIDDLE, DECK[1]));
    steps(&mut m, foot, head, 2.6, [map::ground(foot), FLOOR], Mat::Trim);
    // White blocks in two heights at both sides of the steps, for the urns.
    for u in portico::URNS {
        m.solid(Mat::Trim, plan([u - 0.45, 0.5, u + 0.45, 1.35]), FOOT, 38.95);
        m.solid(Mat::Trim, plan([u - 0.45, 1.35, u + 0.45, DECK[1]]), FOOT, FLOOR + 0.03);
    }
    // The long flight from the street up to the terrace.
    let (foot, head) = (at(MIDDLE, -13.6), at(MIDDLE, -7.5));
    let (low, high) = (map::ground(foot), map::ground(head));
    // The slope bulges a little, so the steps lie just over it.
    steps(&mut m, foot, head, 2.0, [low + 0.14, high + 0.14], Mat::Concrete);
    for u in [MIDDLE - 1.12, MIDDLE + 1.12] {
        handrail(&mut m, at(u, -13.6), at(u, -7.5), [low, high], Mat::Charcoal);
    }
    m.sign(
        "1261",
        Mat::Charcoal,
        at(MIDDLE, HOUSE[1] - 0.11),
        42.54,
        -FRAME.v,
        0.024,
    );
    m
});
