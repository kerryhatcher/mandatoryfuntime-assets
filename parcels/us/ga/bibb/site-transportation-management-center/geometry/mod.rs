//! The Macon-Bibb County Regional Transportation Management Center at the corner of Martin Luther King Jr. Boulevard and Hemlock Street, as the
//! traffic center that it was built to be: walls of large pale stones, a round tower at the corner, two tall entrances in stepped frames, and the
//! round operations room that stands out over the roof.
//!
//! The outside is measured and seen. Of the inside only the operations room with its curved wall of screens, the wall of glass before the
//! network room, the open lobby with its stairs and the offices that look down are as somebody remembers them; all else there is made up. Places
//! are on the map, and heights are over the lab's floor. The notes are in `notes/transportation-management-center.md` in the research cache.

mod inside;
mod outside;

use std::sync::LazyLock;

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            facade::{Gap, brickwork},
            kit::wound,
            outdoors::{self, rect},
            parcel::*,
            runs::{Fill, Hole, Kind, Leaf, Run, Side},
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "415 Oak Street, also 773 and 775 Martin Luther King Jr. Boulevard",
    evidence: &[
        Evidence {
            what: "Outline of the walls and the tower, heights of roof, rim and drum, flagpoles",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "The walk of brick, the concrete walk, the lawn and the machines on the roof",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Stone walls, windows, the two stepped entrances, the sign with its three seals, lamps, shrubs, the wall of blocks",
            known: Known::Seen,
            from: "The owner's pictures and Google Street View of November 2026",
        },
        Evidence {
            what: "The round operations room with screens on a curved wall two storeys high, glass before the network room with televisions over it, the lobby open to it, the stairs, and offices that look down",
            known: Known::Seen,
            from: "The owner's memory of a visit",
        },
        Evidence {
            what: "Sizes and places of all rooms, every other room, desks, screens, racks, doors and colours inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides to the north and the west have no windows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(340.0, 826.0),
    open_ground: false,

    cellars: || {
        inside::pieces()
            .into_iter()
            .chain(outside::recesses())
            .map(|p| (p, FLOOR))
            .collect()
    },
    doors: || RUNS.iter().flat_map(|r| r.doors()).collect(),

    tops: || vec![(outside::outline(), ROOF)],

    contents: |s| {
        for run in RUNS.iter() {
            run.draw(s);
        }
        outside::draw(s);
    },
    ground: outside::ground,
};

const FLOOR: f32 = 0.65;
const UPPER: f32 = 4.75;
const ROOF: f32 = 9.3;
/// The top of the walls, and their foot under the ground.
const TOP: f32 = 10.4;
const FOOT: f32 = -0.4;
/// Under the upper floor and under the roof.
const CEILING: f32 = 4.1;
const HIGH: f32 = 9.0;

const STONE: Ink = C(0xb3aa98);
const JOINT: Ink = C(0x94897a);
const FRAME: Ink = C(0xbdb4a2);
const COPING: Ink = C(0x4b4d50);
const GREEN: Ink = C(0x2f6b60);
const WHITE: Ink = C(0xe6e4dc);

/// The outer corners: where the straight walls meet the bent ones, and the middle of the tower.
const NW: Vec2 = vec2(328.8, 817.2);
const NE: Vec2 = vec2(351.35, 817.2);
const EAST: Vec2 = vec2(351.4, 826.0);
const SW: Vec2 = vec2(328.8, 838.1);
const SOUTH: Vec2 = vec2(339.5, 838.1);
const TOWER: Vec2 = vec2(351.55, 838.3);
const ROUND: f32 = 3.05;
/// How the bent walls run from their corners to the tower, how far, and out from them.
const EAST_WAY: Vec2 = vec2(0.235, 0.972);
const EAST_OUT: Vec2 = vec2(0.972, -0.235);
const EAST_LONG: f32 = 10.66;
const SOUTH_WAY: Vec2 = vec2(0.970, 0.243);
const SOUTH_OUT: Vec2 = vec2(-0.243, 0.970);
const SOUTH_LONG: f32 = 10.41;
/// How far in from the wall the glass of the entrances stands, their middle along the wall, and half their width.
const DEEP: f32 = 2.2;
const DOOR: f32 = 4.5;
const HALF: f32 = 2.9;

fn on(from: Vec2, way: Vec2, out: Vec2, u: f32, d: f32) -> Vec2 {
    from + way * u + out * d
}

/// The middle of the operations room, and how far its walls are from it at the corners.
const HUB: Vec2 = vec2(340.2, 826.8);
const HUB_R: f32 = 5.9;

/// A corner of a shape with twelve sides round the operations room.
fn corner(k: usize, r: f32) -> Vec2 {
    let a = (15.0 + 30.0 * k as f32).to_radians();
    HUB + vec2(a.cos(), a.sin()) * r
}

/// The places of the tower's facets, from the wall on the south round to that on the east.
const FACETS: usize = 14;
fn tower(i: usize, r: f32) -> Vec2 {
    let a = (129.9 - 169.4 * i as f32 / FACETS as f32).to_radians();
    TOWER + vec2(a.cos(), a.sin()) * r
}

const fn outer() -> Side {
    Side {
        wall: STONE,
        trim: FRAME,
        kind: Kind::Plain,
        floor: None,
    }
}
const fn room(wall: Ink, floor: f32) -> Side {
    Side {
        wall,
        trim: C(0x5d6468),
        kind: Kind::Plain,
        floor: Some(floor),
    }
}

fn run(a: Vec2, b: Vec2, sides: [Side; 2], thick: [f32; 2], y: [f32; 2], holes: Vec<Hole>) -> Run {
    Run {
        a,
        b,
        sides,
        thick,
        foot: y[0],
        high: y[1],
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes,
    }
}
fn glass(u: f32, half: f32, y: [f32; 2], count: usize) -> Hole {
    Hole {
        at: [u - half, u + half],
        y,
        fill: Fill::Glass(count),
    }
}

fn door(u: f32, floor: f32, id: &'static str, label: &'static str, back: bool, left: bool) -> Hole {
    Hole {
        at: [u - 0.48, u + 0.48],
        y: [floor, floor + 2.15],
        fill: Fill::Door(Leaf {
            id,
            label,
            mat: Mat::OakFloor,
            panes: 0,
            back,
            left,
            open: true,
        }),
    }
}

/// The windows in the straight walls: from the left end of the wall as seen from outside, with their heights.
const SOUTH_WINDOWS: [f32; 2] = [4.2, 8.45];
const SIGN_WINDOW: f32 = 6.1;
const WINDOW: f32 = 0.57;
const LOW: [f32; 2] = [1.8, 3.0];
const TALL: [f32; 2] = [6.05, 7.2];

static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let mut all = Vec::new();
    let shell = |a, b, holes| run(a, b, [outer(), room(WHITE, FLOOR)], [0.28, 0.12], [FOOT, TOP], holes);
    all.push(shell(NW, SW, vec![]));
    all.push(shell(
        SW,
        SOUTH,
        SOUTH_WINDOWS
            .into_iter()
            .flat_map(|u| [glass(u, WINDOW, LOW, 1), glass(u, WINDOW, TALL, 1)])
            .collect(),
    ));
    all.push(shell(
        EAST,
        NE,
        vec![glass(SIGN_WINDOW, WINDOW, LOW, 1), glass(SIGN_WINDOW, WINDOW, TALL, 1)],
    ));
    all.push(shell(NE, NW, vec![]));
    for i in 0..FACETS {
        let (a, b) = (tower(i, ROUND), tower(i + 1, ROUND));
        let long = a.distance(b);
        let holes = match i {
            1 => vec![glass(long / 2.0, long / 2.0 - 0.06, [1.7, 2.6], 1)],
            3..=5 => vec![glass(long / 2.0, long / 2.0 - 0.02, [3.95, 5.85], 1)],
            11 => vec![glass(long / 2.0, long / 2.0 - 0.06, [6.2, 7.35], 1)],
            12 => vec![glass(long / 2.0, long / 2.0 - 0.06, [7.15, 8.5], 1)],
            _ => vec![],
        };
        all.push(shell(a, b, holes));
    }
    // The walls behind the bent ones, with the tall glass of the entrances. The first has the doors.
    let bright = |low: f32| glass(DOOR, 0.92, [low, 7.05], 1);
    let beside = |u: f32| glass(u, 0.9, [FLOOR + 0.06, 7.05], 1);
    let back = |a, b, holes| {
        run(
            a,
            b,
            [
                Side { trim: GREEN, ..outer() },
                Side {
                    trim: GREEN,
                    ..room(WHITE, FLOOR)
                },
            ],
            [0.06, 0.12],
            [FOOT, ROOF - 0.02],
            holes,
        )
    };
    let doors = Leaf {
        id: "tmc_door_left",
        label: "Traffic management center",
        mat: Mat::Teal,
        panes: 2,
        back: true,
        left: true,
        open: false,
    };
    const FROM: f32 = DOOR - HALF - 0.33;
    const TO: f32 = DOOR + HALF + 0.33;
    let u = DOOR - FROM;
    let at = |hole: Hole, by: f32| Hole {
        at: hole.at.map(|x| x - by),
        ..hole
    };
    all.push(back(
        on(SOUTH, SOUTH_WAY, SOUTH_OUT, FROM, -DEEP),
        on(SOUTH, SOUTH_WAY, SOUTH_OUT, TO, -DEEP),
        vec![
            Hole {
                at: [u - 0.92, u + 0.92],
                y: [FLOOR, FLOOR + 2.3],
                fill: Fill::Pair(doors, "tmc_door_right"),
            },
            at(bright(FLOOR + 2.42), FROM),
            at(beside(DOOR - 1.9), FROM),
            at(beside(DOOR + 1.9), FROM),
        ],
    ));
    all.push(back(
        on(EAST, EAST_WAY, EAST_OUT, TO, -DEEP),
        on(EAST, EAST_WAY, EAST_OUT, FROM, -DEEP),
        vec![
            at(bright(FLOOR + 0.06), FROM),
            at(beside(DOOR - 1.9), FROM),
            at(beside(DOOR + 1.9), FROM),
        ],
    ));
    all.extend(inside::runs());
    all
});
