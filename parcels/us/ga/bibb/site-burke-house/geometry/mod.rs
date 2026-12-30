//! The Thomas C. Burke House, 1085 Georgia Avenue, known as the Burke Mansion: a Queen Anne house of red brick with a
//! round tower under a tall cone, a curved porch of fluted columns, and a bow window under a terracotta rail.
//!
//! The house is turned to the block, so it has its own frame: `u` is to the right as seen from Georgia Avenue, and `v`
//! is the way in, both in metres. Heights are above the lab's floor, 103.0 m above sea level. It can't be walked into,
//! but its porch can be walked on. Sources are in `docs/research/burke-house.md`.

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
    address: "1085 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, flat top of the roof, chimneys and the edge of the porch",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, porch and colours",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, Burke House.jpg and Burke Mansion Daytime.jpg",
        },
        Evidence {
            what: "West and east sides, and the chimneys",
            known: Known::Seen,
            from: "Photos of 1971 in the National Register nomination, which show them from far away",
        },
        Evidence {
            what: "Height of the cone and its spire",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors and trim, and where the windows of the sides and the back are",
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
    at: Vec2::new(-843.6, 134.8),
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
            s.mat(Mat::DarkLeaf).tuft(up(at(u, v), r * 0.75), Vec3::new(r, r, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &plan([-9.0, -13.0, 11.0, -2.0]), 1);
        s.lay(tile, Mat::Concrete, &plan(WALK), 2);
    },
};

const BRICK: Ink = C(0xa64a30);
const DEEP: Ink = C(0x8c3a26);
const CREAM: Ink = C(0xd8ccb6);
const PALE: Ink = C(0xc6baa4);
const SLATE: Ink = C(0x8d8983);

const FOOT: f32 = 37.0;
const FLOOR: f32 = 39.6;
const EAVES: f32 = 48.2;
const WEST: f32 = -5.2;
const EAST: f32 = 9.0;
/// The front wall between the tower and the wing, and the front of the wing.
const FRONT: f32 = 1.6;
const WING: f32 = -2.2;
const BACK: f32 = 26.0;
/// The west side of the wing, and its middle.
const SIDE: f32 = 2.9;
const MIDDLE: f32 = 5.95;
/// The narrow bay with the door in it: its middle, half its width, and its front.
const DOOR: f32 = 1.55;
const HALF: f32 = 1.15;
const BAY: f32 = 1.0;
/// The middle of the tower, and how wide it is.
const TOWER: [f32; 2] = [-4.5, 1.7];
const ROUND: f32 = 1.45;

const WALK: [f32; 4] = [DOOR - 1.0, -15.2, DOOR + 1.0, -4.8];
const BUSHES: [[f32; 3]; 8] = [
    [-9.6, -4.6, 1.2],
    [-4.6, -5.7, 0.95],
    [-7.2, -5.6, 0.5],
    [-0.6, -3.7, 0.8],
    [3.8, -4.3, 0.85],
    [8.7, -4.0, 1.0],
    [10.2, -2.6, 0.9],
    [7.0, -4.2, 0.5],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-839.0, 146.0),
    u: Vec2::new(0.857_167, -0.515_038),
    v: Vec2::new(-0.515_038, -0.857_167),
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

/// The corners of the bow window, from its left end. Each side of it is flat.
fn bow(grow: f32) -> Vec<[f32; 2]> {
    (0..=5)
        .map(|i| std::f32::consts::PI * (1.0 - i as f32 / 5.0))
        .map(|a| [MIDDLE + (1.95 + grow) * a.cos(), WING - (1.1 + grow) * a.sin()])
        .collect()
}

/// A corner of the tower. It has twelve flat sides, one of which looks straight ahead.
fn tower_corner(i: usize, r: f32) -> [f32; 2] {
    let a = std::f32::consts::PI * (i as f32 + 0.5) / 6.0;
    [TOWER[0] - r * a.sin(), TOWER[1] - r * a.cos()]
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, top: f32| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall: BRICK,
        look: Look::Blank,
    };
    vec![
        block(plan([WEST, FRONT, EAST, BACK]), EAVES - 0.1),
        block(plan([SIDE, WING, EAST, FRONT]), EAVES - 0.1),
        block(plan([DOOR - HALF, BAY, DOOR + HALF, FRONT]), 49.7),
        block(plan([-6.3, 7.1, WEST, 11.5]), EAVES - 0.1),
        block(plan([EAST, 20.6, 10.8, BACK]), 44.0),
        block(FRAME.outline(&bow(0.0)), 44.2),
        block(
            FRAME.outline(&std::array::from_fn::<_, 12, _>(|i| tower_corner(i, ROUND))),
            49.2,
        ),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in porch::decks() {
        m.floor(deck.clone(), FLOOR, 0.12, Mat::Concrete, Mat::Concrete);
        m.solid(Mat::Concrete, deck, FOOT, FLOOR - 0.12);
    }
    let (foot, head) = (at(DOOR, -4.8), at(DOOR, -2.27));
    let ground = map::ground(foot) - 0.02;
    steps(&mut m, foot, head, 2.0, [ground, FLOOR], Mat::Concrete);
    // The stone cheeks at both sides come down in steps too.
    for way in [-1.0, 1.0] {
        for i in 0..5 {
            let (a, b) = (DOOR + way * 1.02, DOOR + way * 1.32);
            let v = -4.8 + i as f32 * 0.506;
            m.solid(
                Mat::Concrete,
                plan([a.min(b), v, a.max(b), v + 0.506]),
                FOOT,
                ground + 0.65 + (FLOOR - ground) * i as f32 / 5.0,
            );
        }
    }
    m
});
