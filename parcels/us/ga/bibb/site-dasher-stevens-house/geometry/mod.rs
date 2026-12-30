//! The Dasher-Stevens House, 904 Orange Terrace: a clapboard house that got a face of hard tan brick and red terracotta
//! in about 1904, with six two-story columns in front and a balcony over the door.
//!
//! The house is turned to the block, so it has its own frame: `u` is to the right as seen from Orange Terrace, and `v`
//! is the way in, both in metres. Heights are above the lab's floor, 103.0 m above sea level. It can be walked into, but
//! for the closed end of the west porch. Sources are in `docs/research/dasher-stevens-house.md` and, for the rooms, in
//! `parcels/orange-ter-904/research.md` in the research cache.

mod front;
mod roof;
mod rooms;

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
    address: "904 Orange Ter",
    evidence: &[
        Evidence {
            what: "Outline, eaves, roofs, porches and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m. A tree hides the front left corner",
        },
        Evidence {
            what: "Front, columns, balcony, steps and colours",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Dasher-Stevens House.JPG",
        },
        Evidence {
            what: "East side, side porch, and details of brick and terracotta",
            known: Known::Seen,
            from: "Photos of 1971 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors, columns and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The west side and the back, and what is behind the closed end of the west porch",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms of the first floor and how they join",
            known: Known::Seen,
            from: "Plan of about 1904, in a planning case of 2026, looked at only",
        },
        Evidence {
            what: "Mahogany panels, parquet floors and high mantels with mirrors",
            known: Known::Seen,
            from: "The text of the National Register nomination",
        },
        Evidence {
            what: "Where the walls between the rooms are now, the upper floor, all furniture, and a straight stair in place of one in the shape of a U",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-522.4, 989.5),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        front::draw(s);
        roof::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(at(u, v), r * 0.8), Vec3::new(r, r * 1.2, r));
        }
        MODEL.draw(s);
        HOME.draw(s, &HOME_MODEL);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &plan([-9.0, -8.0, 9.5, 2.6]), 1);
        for r in WALKS {
            s.lay(tile, Mat::RedPaver, &plan(r), 2);
        }
    },
};

const BRICK: Ink = C(0x967660);
const TERRA: Ink = C(0xa5422e);
const DARK: Ink = C(0x84331f);
const CREAM: Ink = C(0xd8d0ba);
const PALE: Ink = C(0xc4bba4);
const WHITE: Ink = C(0xe6e3da);
const RED: Ink = C(0xa8543f);

const FOOT: f32 = 34.8;
const FLOOR: f32 = 36.9;
const EAVES: f32 = 44.25;
const LOW: f32 = 40.6;
/// The middle of the front, the edge of the floor, the line of the columns, and the wall behind them.
const MIDDLE: f32 = 0.1;
const EDGE: f32 = 2.5;
const ROW: f32 = 2.98;
const FRONT: f32 = 5.6;
/// Half the width of the front.
const HALF: f32 = 6.0;
/// The sides and the back of the part behind it.
const EAST: f32 = -8.0;
const WEST: f32 = 6.4;
const TURN: f32 = 9.9;
const BACK: f32 = 18.2;
/// The low part at the back.
const REAR: [f32; 4] = [-7.4, BACK, 8.0, 24.8];
/// The closed end of the west porch.
const CLOSED: [f32; 4] = [HALF + MIDDLE, 6.4, 8.6, 13.0];

const WALKS: [[f32; 4]; 2] = [[-1.2, -8.0, 1.4, -2.2], [-2.9, -2.2, 3.1, 0.4]];
const BUSHES: [[f32; 3]; 5] = [
    [-5.6, 1.2, 0.95],
    [6.0, 1.3, 1.05],
    [-7.6, 1.4, 0.7],
    [8.0, 1.4, 0.7],
    [4.9, -0.7, 0.45],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-517.0, 976.0),
    u: Vec2::new(-0.913_545, -0.406_737),
    v: Vec2::new(-0.406_737, 0.913_545),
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

/// The floors of the porches: the front with its round corner on the west, and the strip down the east side.
fn decks() -> Vec<Vec<[f32; 2]>> {
    let end = 8.7;
    let corner = 2.4;
    let mut terrace = vec![[MIDDLE, FRONT], [MIDDLE, EDGE], [end - corner, EDGE]];
    terrace.extend(
        (1..=6)
            .map(|i| std::f32::consts::FRAC_PI_2 * i as f32 / 6.0)
            .map(|a| [end - corner + corner * a.sin(), EDGE + corner - corner * a.cos()]),
    );
    terrace.push([end, FRONT]);
    vec![
        FRAME.outline(&terrace),
        plan([MIDDLE + HALF, FRONT, end, CLOSED[1]]),
        plan([-9.75, EDGE, MIDDLE, FRONT]),
        plan([-9.75, FRONT, MIDDLE - HALF, TURN]),
        plan([-9.75, TURN, EAST, BACK]),
    ]
}

/// The part of the back with two floors. Its corners are cut.
const CUT: [[f32; 2]; 6] = [
    [-7.0, 18.2],
    [-2.2, 18.2],
    [-2.2, 20.0],
    [-3.4, 21.2],
    [-5.8, 21.2],
    [-7.0, 20.0],
];

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, foot: f32, top: f32| Block {
        plan: Cow::Owned(plan),
        foot,
        top,
        wall: BRICK,
        look: Look::Blank,
    };
    vec![
        block(plan(CLOSED), FOOT, LOW - 0.1),
        // It stands on the low part at the back.
        block(FRAME.outline(&CUT), LOW - 0.05, EAVES - 0.1),
    ]
});

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in decks() {
        m.floor(deck.clone(), FLOOR, 0.12, Mat::RedPaver, Mat::Concrete);
        m.solid(Mat::Concrete, deck, FOOT, FLOOR - 0.12);
    }
    let (foot, head) = (at(MIDDLE, 0.4), at(MIDDLE, EDGE));
    steps(&mut m, foot, head, 7.0, [map::ground(foot), FLOOR], Mat::Concrete);
    // Rough stone blocks with lions stand at both ends of the steps.
    for u in [MIDDLE - 4.05, MIDDLE + 4.05] {
        m.solid(Mat::Concrete, plan([u - 0.48, 0.3, u + 0.48, 1.25]), FOOT, 36.45);
        m.solid(Mat::Concrete, plan([u - 0.48, 1.25, u + 0.48, EDGE]), FOOT, FLOOR);
    }
    m
});
