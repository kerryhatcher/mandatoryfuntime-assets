//! Betts Stadium at Mercer, for soccer, and the second pitch east of it: the stand with its press box of brick, the house for
//! drinks beside it, the pitch with its goals, shelters, board and masts.
//!
//! In the frame `u` runs along the pitch to the east and `v` across it to the south, from its middle. Heights are above the lab's
//! floor, 103.0 m above sea level. Sources are in `notes/mercer-tennis-golf-arena.md` in the research cache.

mod pitch;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::{beam, stands::words},
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, drum,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Betts Stadium, Macon University",
    evidence: &[
        Evidence {
            what: "The stand with its rows, press box, house, masts and board: place and height; the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Both pitches with their lines and goals, walks, fences, shelters, bleachers and shrubs",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, gable, windows and stairs of the press box, orange awnings of the house, the board on two piers of brick",
            known: Known::Seen,
            from: "Google's 3D view, looked at on 28 December 2026",
        },
        Evidence {
            what: "What stands in the press box, the shutters of the house, the height of fences and shelters, and the words on the board but its name",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-726.0, 1931.0)],
    ..Parcel::EMPTY
};

/// The middle of the pitch, and the ways along and across it.
const MIDDLE: Vec2 = Vec2::new(-689.5, 1973.35);
const U: Vec2 = Vec2::new(0.99802, -0.0629);
const V: Vec2 = Vec2::new(0.0629, 0.99802);
/// The walk along the front of the stand, and the rows behind it.
const WALK: f32 = 20.0;
const SIDES: [f32; 2] = [-13.3, 8.3];
const FRONT: f32 = -38.3;
const FIRST: f32 = -39.9;
const DEEP: f32 = 0.7;
const RISE: f32 = 0.2;
const ROWS: usize = 8;
const BACK: f32 = FIRST - DEEP * ROWS as f32;
/// The benches between the two ways up.
const BENCHES: [[f32; 2]; 3] = [[-13.1, -8.9], [-7.8, 2.2], [3.3, 8.1]];
/// From and to of the press box in the frame.
const PRESS_BOX: [f32; 2] = [-9.1, 4.1];
/// The ramp comes from the west, and steps from the east.
const RAMP: f32 = -23.2;
const STEPS: f32 = 9.9;
const ENTRY: f32 = -39.1;

fn at(u: f32, v: f32) -> Vec2 {
    MIDDLE + U * u + V * v
}
fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
fn turned(corners: Vec<Vec2>) -> Vec<[f32; 2]> {
    wound(corners.into_iter().map(Into::into).collect())
}
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    turned(vec![at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)])
}

const BRICK: Ink = C(0x9a5540);
const PALE: Ink = C(0xe9e6dd);
/// The press box stands behind the rows, with its floor a storey up. Below it is a closed store.
static PRESS: Home = Home {
    at: [-694.85, 1928.1, -3.6],
    floor: 22.1,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: PALE,
        shutter: C(0x2a2d30),
        roof: C(0xdfe1df),
        door: C(0x3a3f43),
    },
    parts: &[
        Part::new([-6.6, 0.0, 6.6, 5.2], 5.1, 0.05, Crown::Flat(0.4)),
        Part::new([-2.1, 0.0, 2.1, 5.2], 5.5, 0.05, Crown::Deep(6.8)).on(5.1),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[hole(Kind::Fixed([4, 1]), &[-4.3, 0.0, 4.3], 1.8, [1.0, 2.2])],
        ),
        (On::Right(6.6), &[hole(Kind::Fixed([1, 1]), &[1.3], 0.55, [1.0, 2.2])]),
        (
            On::Back(5.2),
            &[
                hole(Kind::Door, &[2.6], 0.47, [0.0, 2.15]),
                hole(Kind::Fixed([1, 1]), &[-3.6, -2.2], 0.42, [0.95, 2.2]),
            ],
        ),
    ],

    signs: &[Plate {
        on: On::Front(0.0),
        at: [0.0, 4.55],
        text: "MACON UNIVERSITY",
        dot: 0.052,
        mat: Mat::Navy,
        board: Plank::None,
    }],
    envelope: Some(&Envelope {
        name: "betts_press_box",
        storeys: &[[0.0, 2.9]],
        trim: C(0x8b9092),
        rooms: &[Section {
            level: 0,
            plan: [-6.6, 0.0, 6.6, 5.2],
        }],
    }),
    ..Home::EMPTY
};

/// The house for drinks and tickets, closed but for its shutters under the awnings.
static HOUSE: Home = Home {
    at: [-725.35, 1934.1, -3.6],
    floor: 19.45,
    coat: Coat {
        wall: C(0xb49a7c),
        boards: None,
        base: C(0xa9674c),
        trim: C(0xe4dfd2),
        shutter: C(0x2a2d30),
        roof: C(0xe8e8e3),
        door: C(0x3a3f43),
    },
    parts: &[Part::new([-4.6, 0.0, 4.6, 5.2], 2.75, 0.1, Crown::Flat(0.15))],
    walls: &[
        (On::Front(0.0), &[hole(Kind::Louvre, &[-2.6, 1.9], 1.2, [0.95, 2.1])]),
        (On::Left(-4.6), &[hole(Kind::Louvre, &[2.6], 1.4, [0.95, 2.1])]),
        (On::Back(5.2), &[hole(Kind::Door, &[-2.6], 0.47, [0.0, 2.1])]),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [-4.0, -1.2],
            top: 2.6,
            down: 0.4,
            out: 1.3,
            edge: 0.2,
            ink: C(0xe0602a),
        },
        Awning {
            on: On::Front(0.0),
            span: [0.5, 3.3],
            top: 2.6,
            down: 0.4,
            out: 1.3,
            edge: 0.2,
            ink: C(0xe0602a),
        },
        Awning {
            on: On::Left(-4.6),
            span: [0.6, 4.6],
            top: 2.6,
            down: 0.4,
            out: 1.0,
            edge: 0.2,
            ink: C(0xe0602a),
        },
        Awning {
            on: On::Back(5.2),
            span: [-3.4, -1.8],
            top: 2.6,
            down: 0.3,
            out: 0.8,
            edge: 0.2,
            ink: C(0xe0602a),
        },
    ],
    ..Home::EMPTY
};
static HOMES: [&Home; 2] = [&PRESS, &HOUSE];
static MODELS: LazyLock<[Model; 2]> = LazyLock::new(|| HOMES.map(|h| h.model()));
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    HOMES.into_iter().zip(MODELS.iter())
}

/// The landing before the door of the press box and the stair up to it, along the wall at the back: in the frame of the press box.
const LANDING: [f32; 4] = [0.6, 5.16, 4.4, 6.6];
const STAIR: [f32; 2] = [-6.0, 0.62];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [west, east] = SIDES;
    // The walk and the rows: boards of metal on frames, each lapped a little by the next.
    m.floor(
        plan([west, FIRST - 0.03, east, FRONT]),
        WALK,
        0.1,
        Mat::Metal,
        Mat::Steel,
    );
    for k in 0..ROWS {
        let (v, y) = (FIRST - DEEP * k as f32, WALK + RISE * k as f32);
        if k > 0 {
            m.floor(
                plan([west, v - DEEP - if k + 1 < ROWS { 0.02 } else { 0.0 }, east, v]),
                y,
                0.05,
                Mat::Metal,
                Mat::Steel,
            );
            m.show(Mat::Steel, plan([west, v - 0.03, east, v - 0.01]), y - RISE, y - 0.05);
        } else {
            m.floor(plan([west, v - DEEP - 0.02, east, v]), y, 0.05, Mat::Metal, Mat::Steel);
        }
    }
    let top = WALK + RISE * (ROWS - 1) as f32;
    // Nobody gets under it, or falls off it.
    m.edge(at(west, FRONT), at(east, FRONT), 0.08, 18.6, WALK + 1.1);
    m.solid(
        Mat::Charcoal,
        plan([west, FRONT + 0.05, east, FRONT + 0.22]),
        18.9,
        WALK - 0.05,
    );
    for u in [west, east] {
        m.edge(at(u, FIRST + 0.1), at(u, BACK), 0.08, 18.6, top + 1.1);
        m.edge(at(u, FRONT), at(u, FIRST), 0.08, 18.6, WALK - 0.1);
    }
    for [a, b] in [[west, PRESS_BOX[0]], [PRESS_BOX[1], east]] {
        m.edge(at(a, BACK), at(b, BACK), 0.08, 18.6, top + 1.1);
    }
    let foot = |u: f32| map::ground(at(u, ENTRY)) + 0.02;
    m.ramp(
        at(RAMP, ENTRY),
        at(west + 0.04, ENTRY),
        1.36,
        foot(RAMP),
        WALK,
        0.12,
        Mat::Metal,
        Mat::Steel,
    );
    outdoors::steps(
        &mut m,
        at(STEPS, ENTRY),
        at(east - 0.04, ENTRY),
        1.36,
        [foot(STEPS), WALK],
        Mat::Metal,
    );
    for v in [ENTRY - 0.72, ENTRY + 0.72] {
        m.edge(at(RAMP + 0.3, v), at(west, v), 0.08, 18.6, WALK + 1.0);
        m.edge(at(east, v), at(STEPS - 0.2, v), 0.08, 18.6, WALK + 1.0);
    }
    // The stair at the back.
    let site = PRESS.site();
    let [u0, v0, u1, v1] = LANDING;
    let floor = PRESS.floor - 0.03;
    m.floor(wound(site.plan(LANDING)), floor, 0.16, Mat::Steel, Mat::Steel);
    let middle = (v0 + v1) / 2.0 + 0.02;
    let low = map::ground(site.at(STAIR[0], middle));
    outdoors::steps_open(
        &mut m,
        site.at(STAIR[0], middle),
        site.at(STAIR[1], middle),
        1.3,
        [low, floor],
        Mat::Steel,
    );
    for (a, b, low) in [
        ([STAIR[0] + 0.1, v1], [u0, v1], 18.4),
        ([u0, v1], [u1, v1], floor - 0.1),
        ([u1, v0], [u1, v1], floor - 0.1),
    ] {
        m.edge(site.at(a[0], a[1]), site.at(b[0], b[1]), 0.08, low, floor + 1.05);
    }
    m.edge(site.at(-0.9, 5.2), site.at(-0.9, v1), 0.08, 18.4, 20.9);
    for u in [u0 + 0.1, u1 - 0.1] {
        m.solid(
            Mat::Steel,
            outdoors::round(site.at(u, v1 - 0.08), 0.06, 8),
            18.4,
            floor - 0.16,
        );
    }
    pitch::build(&mut m);
    m
});

static DETAIL: Detail = Detail {
    at: Vec2::new(-695.0, 1930.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).collect(),

    tops: || homes().flat_map(|(h, _)| h.tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        draw(s);
        pitch::draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
    },
    ground: |s, tile| {
        homes().for_each(|(h, _)| h.ground(s, tile));
        pitch::paint(s, tile);
    },
};

/// Benches and rails of the stand and its stair.
fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    for k in 0..ROWS {
        let (v, y) = (FIRST - DEEP * k as f32 - 0.45, WALK + RISE * k as f32);
        for [a, b] in BENCHES {
            block(
                s,
                C(0xc3c8ca),
                lift(at((a + b) / 2.0, v), y + 0.41),
                way(U),
                Vec3::new(b - a, 0.05, 0.26),
            );
            for i in 0..=2 {
                let p = at(a + 0.2 + (b - a - 0.4) * i as f32 / 2.0, v);
                beam(s, steel, lift(p, y), lift(p, y + 0.39), 0.05, 0.05);
            }
        }
    }
    let top = WALK + RISE * (ROWS - 1) as f32;
    let [west, east] = SIDES;
    let ground = |p: Vec2| map::ground(p) - 0.1;
    // The posts of the rows go down to the ground, and those of the stair at the back only to its floor.
    let mut rail = |a: (Vec2, f32), b: (Vec2, f32), down: bool| {
        for h in [0.4, 0.75, 1.08] {
            beam(s, steel, lift(a.0, a.1 + h), lift(b.0, b.1 + h), 0.045, 0.045);
        }
        let count = (a.0.distance(b.0) / 2.2).ceil() as usize;
        for i in 0..=count {
            let f = i as f32 / count as f32;
            let p = a.0.lerp(b.0, f);
            let y = a.1 + (b.1 - a.1) * f;
            beam(
                s,
                steel,
                lift(p, if down { ground(p) } else { y - 0.12 }),
                lift(p, a.1 + (b.1 - a.1) * f + 1.08),
                0.05,
                0.05,
            );
        }
    };
    rail((at(west, FRONT), WALK), (at(east, FRONT), WALK), true);
    for u in [west, east] {
        rail((at(u, FIRST + 0.1), WALK), (at(u, BACK), top), true);
    }
    rail((at(west, BACK), top), (at(PRESS_BOX[0] - 0.05, BACK), top), true);
    rail((at(PRESS_BOX[1] + 0.05, BACK), top), (at(east, BACK), top), true);
    for v in [ENTRY - 0.72, ENTRY + 0.72] {
        rail(
            (at(RAMP + 0.3, v), map::ground(at(RAMP, ENTRY))),
            (at(west, v), WALK),
            true,
        );
        rail(
            (at(east, v), WALK),
            (at(STEPS - 0.2, v), map::ground(at(STEPS, ENTRY)) + 0.1),
            true,
        );
    }
    let site = PRESS.site();
    let [u0, v0, u1, v1] = LANDING;
    let floor = PRESS.floor - 0.03;
    rail(
        (site.at(STAIR[0] + 0.1, v1), map::ground(site.at(STAIR[0], v1))),
        (site.at(u0, v1), floor),
        false,
    );
    rail((site.at(u0, v1), floor), (site.at(u1, v1), floor), false);
    rail((site.at(u1, v1), floor), (site.at(u1, v0 + 0.1), floor), false);
}
