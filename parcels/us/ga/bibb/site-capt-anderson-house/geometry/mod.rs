//! The Captain R. J. Anderson House, 1730 West End Avenue, on the campus of Mercer University: a frame cottage with
//! three gables in a row, trimmed with scalloped boards, and a porch set back between its two wings.
//!
//! The house is turned to the block, so it has its own frame: `u` is to the right as seen from the drive in front, and
//! `v` is the way in, both in metres. Heights are above the lab's floor, 103.0 m above sea level. It can't be walked
//! into. Sources are in `docs/research/capt-anderson-house.md`.

mod front;
mod roof;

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
            kit::Model,
            outdoors::{handrail, steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "1730 West End Ave",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, chimneys and the flat part behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, porch and colours",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Capt. R. J. Anderson House.JPG, and three of 1971 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors of the sides and the back",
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
    at: Vec2::new(-1442.4, 1849.1),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        roof::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(at(u, v), r * 0.7), Vec3::new(r, r * 0.9, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &plan([-13.0, -10.9, 12.0, -4.0]), 1);
        s.lay(tile, Mat::RedPaver, &plan(WALK), 2);
    },
};

const BOARD: Ink = C(0xc9c4bb);
const LAP: Ink = C(0xb7b2a9);
const WHITE: Ink = C(0xeceae5);
const BLACK: Ink = C(0x35302f);
const SHINGLE: Ink = C(0x77787a);

const FOOT: f32 = 41.0;
const FLOOR: f32 = 43.35;
const EAVES: f32 = 47.4;
/// The middle of each wing, and half its width.
const WING: f32 = 7.0;
const HALF: f32 = 2.8;
/// The front of the wings, the front of the porch, and the wall behind it.
const FRONT: f32 = -3.8;
const STEP: f32 = -1.2;
const WALL: f32 = 1.2;

const PORCH: [f32; 4] = [-WING + HALF, STEP - 0.25, WING - HALF, WALL];
const WALK: [f32; 4] = [-1.3, -9.9, 1.3, -3.4];
const TERRACE: [f32; 4] = [-13.2, -5.6, -10.4, 1.2];
const BUSHES: [[f32; 3]; 14] = [
    [-9.6, -5.0, 0.6],
    [-8.4, -5.0, 0.6],
    [-7.2, -5.0, 0.6],
    [-6.0, -5.0, 0.6],
    [-4.9, -5.0, 0.6],
    [-2.7, -2.9, 0.65],
    [-3.6, -2.7, 0.5],
    [2.7, -2.9, 0.65],
    [3.6, -2.7, 0.5],
    [4.9, -5.0, 0.6],
    [6.0, -5.0, 0.6],
    [7.2, -5.0, 0.6],
    [8.4, -5.0, 0.6],
    [9.6, -5.0, 0.65],
];

/// The middle of the front, and the two ways of the house's own frame.
const ORIGIN: Vec2 = Vec2::new(-1445.5, 1844.0);
const RIGHT: Vec2 = Vec2::new(-0.857_167, 0.515_038);
const IN: Vec2 = Vec2::new(0.515_038, 0.857_167);

fn at(u: f32, v: f32) -> Vec2 {
    ORIGIN + RIGHT * u + IN * v
}
fn p3(u: f32, y: f32, v: f32) -> Vec3 {
    let p = at(u, v);
    Vec3::new(p.x, y, p.y)
}
/// The outline of `[u0, v0, u1, v1]`.
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
        .map(|[u, v]| at(u, v).to_array())
        .to_vec()
}
fn cuboid(s: &mut Scene, paint: Ink, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2], [v0, v1]: [f32; 2]) {
    block(
        s,
        paint,
        p3((u0 + u1) / 2.0, (y0 + y1) / 2.0, (v0 + v1) / 2.0),
        Vec3::new(RIGHT.x, 0.0, RIGHT.y),
        Vec3::new(u1 - u0, y1 - y0, v1 - v0),
    );
}
fn facing(v: f32) -> Face {
    Face::new(p3(0.0, 0.0, v), Vec3::new(-IN.x, 0.0, -IN.y))
}
/// Its own `u` is `-u`.
fn behind(v: f32) -> Face {
    Face::new(p3(0.0, 0.0, v), Vec3::new(IN.x, 0.0, IN.y))
}
/// Its own `u` is `v`.
fn right(u: f32) -> Face {
    Face::new(p3(u, 0.0, 0.0), Vec3::new(RIGHT.x, 0.0, RIGHT.y))
}
/// Its own `u` is `-v`.
fn left(u: f32) -> Face {
    Face::new(p3(u, 0.0, 0.0), Vec3::new(-RIGHT.x, 0.0, -RIGHT.y))
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |r: [f32; 4], top: f32| Block {
        plan: Cow::Owned(plan(r)),
        foot: FOOT,
        top,
        wall: BOARD,
        look: Look::Blank,
    };
    vec![
        block([-WING - HALF, FRONT, -WING + HALF, 2.6], EAVES - 0.1),
        block([WING - HALF, FRONT, WING + HALF, 2.6], EAVES - 0.1),
        block([-7.2, WALL, 6.7, 12.1], EAVES - 0.1),
        block([-4.4, 12.1, 8.3, 19.6], 47.1),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(plan(PORCH), FLOOR, 0.12, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::RedBrick, plan(PORCH), FOOT, FLOOR - 0.12);
    m.floor(plan(TERRACE), 43.02, 0.1, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::RedBrick, plan(TERRACE), FOOT, 42.92);
    let ground = |p: Vec2| map::ground(p) - 0.02;
    let (foot, head) = (at(0.0, -3.4), at(0.0, PORCH[1] - 0.02));
    steps(&mut m, foot, head, 2.6, [ground(foot), FLOOR], Mat::Concrete);
    // The rail stops short of the top, to leave room to turn.
    handrail(
        &mut m,
        foot,
        foot.lerp(head, 0.7),
        [ground(foot), ground(foot).lerp(FLOOR, 0.7)],
        Mat::Charcoal,
    );
    for way in [-1.0, 1.0] {
        let (a, b) = (way * 1.32, way * 1.7);
        m.solid(
            Mat::RedBrick,
            plan([f32::min(a, b), -3.3, f32::max(a, b), PORCH[1]]),
            FOOT,
            42.85,
        );
    }
    // The steps at the bank, up from the walk by the drive.
    let (foot, head) = (at(0.0, -11.0), at(0.0, -9.9));
    steps(
        &mut m,
        foot,
        head,
        2.6,
        [ground(foot), ground(head) + 0.04],
        Mat::Concrete,
    );
    handrail(&mut m, foot, head, [ground(foot), ground(head) + 0.04], Mat::Charcoal);
    m
});
