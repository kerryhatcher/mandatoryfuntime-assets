//! The Raines-Carmichael House, 1183 Georgia Avenue: a white house of the 1840s in the shape of a cross, with an
//! eight-sided cupola in the middle and a round porch between its front arms.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street, with `u` 0 in
//! the middle of the house. The arms go off at 45 degrees. Heights are above the lab's floor, 103.0 m above sea level. The
//! hall in the middle, with its free-hanging stair, is built by hand in `hall.rs`, and the rooms of the arms are in `rooms.rs`. Sources are in `docs/research/raines-carmichael-house.md`.

mod grounds;
mod hall;
mod porch;
mod roof;
mod rooms;

mod walls;

use std::{borrow::Cow, f32::consts::FRAC_1_SQRT_2, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            home::Home,
            kit::{Frame, Model},
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0602"],
    address: "1183 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Swimming pool, brick walks, drive and lawn",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Trees of the lot",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Outline of the four arms, eaves, roofs, cupola, front porch and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, front porch, cupola, bay windows and trim",
            known: Known::Seen,
            from: "Photos in the National Register nomination, one of them from the old Historic American Buildings Survey",
        },
        Evidence {
            what: "Sizes of windows, doors, columns and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours: the photos are black and white. Only the white roofs are seen from above",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back porch, the bays of the back arms, and the rooms that fill the corners at both sides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The hall in the middle with a free-hanging stair up to the cupola",
            known: Known::Seen,
            from: "The National Register nomination, 71000265",
        },
        Evidence {
            what: "The railings round the well, the papered walls, the round ornament of the ceiling and the lamp under it",
            known: Known::Seen,
            from: "Photos of 1936 in the National Register nomination",
        },
        Evidence {
            what: "Which way the stair turns, the doors, what each room is for, and all furniture and colours",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-934.0, 190.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).chain(hall::doors()).collect(),

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &hall::FILL);
        for (h, m) in homes() {
            h.draw(s, m);
        }

        walls::draw(s);
        porch::draw(s);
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
        s.lay(
            tile,
            Mat::Water,
            &[
                [-923.4, 179.2],
                [-917.6, 179.0],
                [-916.6, 190.4],
                [-920.6, 190.8],
                [-925.0, 186.6],
            ],
            4,
        );
        s.lay(tile, Mat::Concrete, &plan(WALK), 2);
    },
};

const WHITE: Ink = C(0xe8e5dc);
const SHADE: Ink = C(0xd0ccc1);
const LINE: Ink = C(0xc5c1b6);
const SHUTTER: Ink = C(0x222a28);

const FOOT: f32 = 36.8;
const FLOOR: f32 = 41.1;
/// The roofs of the front porch and the bays.
const LOW: f32 = 45.0;
/// The foot of the deep moulding round the house, and the eaves.
const BEAM: f32 = 47.7;
const EAVES: f32 = 49.4;

/// One arm of the cross. Its axis starts at `from`, on the middle line of the house.
#[derive(Clone, Copy)]
struct Arm {
    from: f32,
    way: Vec2,
    half: f32,
    end: f32,
}

impl Arm {
    /// A place on the arm: how far out along it, and how far to the right of its axis as seen from outside its end.
    fn at(&self, out: f32, side: f32) -> [f32; 2] {
        (Vec2::new(0.0, self.from) + self.way * out + self.way.perp() * side).into()
    }
    fn rect(&self, [o0, s0, o1, s1]: [f32; 4]) -> Vec<[f32; 2]> {
        FRAME.outline(&[self.at(o0, s0), self.at(o0, s1), self.at(o1, s1), self.at(o1, s0)])
    }
    fn end(&self) -> (Face, f32) {
        between(self.at(self.end, -self.half), self.at(self.end, self.half))
    }
}

const fn arm(from: f32, u: f32, v: f32, half: f32, end: f32) -> Arm {
    Arm {
        from,
        way: Vec2::new(u * FRAC_1_SQRT_2, v * FRAC_1_SQRT_2),
        half,
        end,
    }
}
const FRONT: [Arm; 2] = [arm(4.15, -1.0, -1.0, 2.95, 11.3), arm(4.15, 1.0, -1.0, 2.95, 11.3)];
const REAR: [Arm; 2] = [arm(0.1, -1.0, 1.0, 3.25, 11.2), arm(0.1, 1.0, 1.0, 3.25, 11.2)];
/// Where the outer walls of a front and a back arm meet.
const NOTCH: [f32; 2] = [6.41, 1.91];
/// The short walls between the front arms and between the back arms: half their width, and where they are.
const DOOR: [f32; 2] = [0.88, -0.9];
const BACK: [f32; 2] = [2.2, 6.9];

/// Rooms that fill the corners at the sides, in the frames of the back arms: a glazed one beside a tall one at the left,
/// and a tall one at the right.
const SUNROOM: [f32; 4] = [5.6, 4.6, 10.4, 6.4];
const LEFT_ROOM: [f32; 4] = [4.5, 3.25, 10.4, 4.6];
const RIGHT_ROOM: [f32; 4] = [4.5, -5.6, 10.6, -3.25];

const WALK: [f32; 4] = [-0.9, -27.0, 0.9, -11.6];
const BUSHES: [[f32; 3]; 10] = [
    [-2.2, -9.2, 0.7],
    [-3.6, -8.6, 0.75],
    [-5.0, -7.9, 0.7],
    [2.2, -9.2, 0.7],
    [3.6, -8.6, 0.75],
    [5.0, -7.9, 0.7],
    [-7.6, -7.6, 0.8],
    [7.6, -7.6, 0.8],
    [-11.6, -4.2, 0.7],
    [11.6, -4.2, 0.7],
];

static FRAME: Frame = Frame {
    origin: Vec2::new(-934.504, 192.375),
    u: Vec2::new(0.970_296, -0.241_922),
    v: Vec2::new(-0.241_922, -0.970_296),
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

/// The walls all the way round, from the middle of the front, to the right.
fn outline() -> Vec<[f32; 2]> {
    let half = |way: f32| {
        let (front, rear) = (FRONT[1], REAR[1]);
        [
            DOOR,
            front.at(front.end, -front.half),
            front.at(front.end, front.half),
            NOTCH,
            rear.at(rear.end, -rear.half),
            rear.at(rear.end, rear.half),
            BACK,
        ]
        .map(|[u, v]| [u * way, v])
    };
    let mut left = half(-1.0);
    left.reverse();
    [[0.0, DOOR[1]]]
        .into_iter()
        .chain(half(1.0))
        .chain(left)
        .chain([[0.0, DOOR[1]]])
        .collect()
}

/// The outline of a bay with slanting sides at the end of a front arm.
fn bay(arm: &Arm) -> [[f32; 2]; 4] {
    [
        arm.at(arm.end, -1.65),
        arm.at(arm.end + 0.95, -0.95),
        arm.at(arm.end + 0.95, 0.95),
        arm.at(arm.end, 1.65),
    ]
}
/// A square bay at the end of a back arm.
fn box_bay(arm: &Arm) -> [[f32; 2]; 4] {
    [
        arm.at(arm.end, -1.6),
        arm.at(arm.end + 0.7, -1.6),
        arm.at(arm.end + 0.7, 1.6),
        arm.at(arm.end, 1.6),
    ]
}

static ARMS: [&Home; 4] = [
    &rooms::FRONT_LEFT,
    &rooms::FRONT_RIGHT,
    &rooms::REAR_LEFT,
    &rooms::REAR_RIGHT,
];
static HOMES: LazyLock<Vec<Model>> = LazyLock::new(|| ARMS.iter().map(|h| h.model()).collect());
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    ARMS.into_iter().zip(HOMES.iter())
}

/// Its masses, for what is seen from afar and what the rain falls on.
static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, top: f32| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall: WHITE,
        look: Look::Blank,
    };
    let top = EAVES - 0.1;
    let mut all = vec![
        block(plan([-DOOR[0], DOOR[1], DOOR[0], BACK[1]]), top),
        block(plan([-BACK[0], 2.0, BACK[0], BACK[1]]), top),
    ];
    for arm in FRONT.iter().chain(&REAR) {
        all.push(block(arm.rect([0.0, -arm.half, arm.end, arm.half]), top));
    }
    all.extend(FRONT.iter().map(|arm| block(FRAME.outline(&bay(arm)), LOW - 0.1)));
    all.extend(REAR.iter().map(|arm| block(FRAME.outline(&box_bay(arm)), LOW - 0.1)));
    all.push(block(REAR[0].rect(LEFT_ROOM), 47.3));
    all.push(block(REAR[0].rect(SUNROOM), LOW - 0.1));
    all.push(block(REAR[1].rect(RIGHT_ROOM), 48.0));
    all
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();

    for deck in [porch::front(), porch::back()] {
        m.floor(deck.clone(), FLOOR, 0.12, Mat::Trim, Mat::Trim);
        m.solid(Mat::Trim, deck, FOOT, FLOOR - 0.12);
    }
    // The ground close behind the house lies low, and a small bridge crosses it to the yard.
    m.floor(plan(porch::BRIDGE), FLOOR, 0.2, Mat::Trim, Mat::Trim);
    m.solid(Mat::RedBrick, plan(porch::BRIDGE), FOOT, FLOOR - 0.2);
    for u in [-1.05, 0.9] {
        m.solid(
            Mat::RedBrick,
            plan([u, porch::BRIDGE[3], u + 0.15, 13.4]),
            FOOT,
            FLOOR + 0.02,
        );
    }
    for (foot, head, wide) in [
        (at(0.0, -11.6), at(0.0, porch::NOSE), 1.9),
        (at(0.0, 13.3), at(0.0, porch::BRIDGE[3]), 1.8),
    ] {
        steps(&mut m, foot, head, wide, [map::ground(foot), FLOOR], Mat::Concrete);
    }
    m
});
