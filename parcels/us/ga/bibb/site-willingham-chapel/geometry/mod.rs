//! Willingham Chapel at Mercer University, dedicated in 1881: a brick building of three storeys under a mansard roof, with
//! a white clock tower over its door, and a long hall with pointed windows behind.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/mercer-quad.md`.

mod front;
mod grounds;
mod hall;

use std::borrow::Cow;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, bench, rect, round, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Willingham Chapel, Mercer University",
    evidence: &[
        Evidence {
            what: "Outline, eaves and roofs of every part, and the tower up to the cornice over its clock",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front of the tower: stone arch, sign, windows in threes, five narrow windows, cornices, clock, belfry and spire",
            known: Known::Seen,
            from: "Photo of the front on Wikimedia Commons, Mercer University Willingham Hall.jpg",
        },
        Evidence {
            what: "Front beside the tower: windows in pairs, brackets, dark metal mansard and white dormers with curved heads",
            known: Known::Seen,
            from: "The same photo",
        },
        Evidence {
            what: "Hall: brick, with pointed windows between buttresses",
            known: Known::Seen,
            from: "Photo in Mercer's archive, about 1950, mercer_561_4972",
        },
        Evidence {
            what: "Fountain circle, patio with orange umbrellas, brick walks, the wall along the street, and the steps up from it",
            known: Known::Seen,
            from: "County aerial photo of 2025, traced to about 0.3 m",
        },
        Evidence {
            what: "Heights of the belfry and the spire, judged from the photo",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the ends and the back, the gables of the side porches, and the south end of the hall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the walls and piers along the avenue, benches, shrubs, and the shape of the fountain's bowl",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    also: &[Vec2::new(-1190.0, 1645.0)],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1200.0, 1623.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        hall::draw(s);
        grounds::MODEL.draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const BRICK: Ink = C(0x93492f);
/// The bricks fanned over the windows, which are darker.
const DARK_BRICK: Ink = C(0x74351f);
const WHITE: Ink = C(0xe9e6d6);
const STONE: Ink = C(0xb8ab93);
const FOOT: f32 = 35.5;

/// The main building, the part that stands forward in its middle, the tower, the hall and its two porches: each as its
/// lowest x and z and its highest.
const MAIN: [f32; 4] = [-1206.6, 1619.0, -1174.3, 1627.2];
const FORWARD: [f32; 4] = [-1198.1, 1614.9, -1181.7, 1619.0];
const TOWER: [f32; 4] = [-1193.3, 1612.9, -1186.6, 1619.6];
const HALL: [f32; 4] = [-1198.2, 1627.2, -1181.1, 1663.4];
const PORCHES: [[f32; 4]; 2] = [[-1203.0, 1646.4, -1198.2, 1659.4], [-1181.1, 1646.4, -1176.2, 1659.4]];
/// The chimney at the south end of the hall.
const CHIMNEY: [f32; 4] = [-1183.1, 1663.4, -1181.9, 1664.4];
const EAVES: f32 = 53.4;
const ROOF: f32 = 57.35;
const TOWER_BRICK: f32 = 57.3;
const HALL_EAVES: f32 = 48.5;
/// The porches' ridge and eaves. The south side of the roof comes further down.
const PORCH_RIDGE: (f32, f32) = (1650.6, 48.9);
const PORCH_EAVES: [f32; 2] = [46.8, 44.6];

const fn block(plan: &'static [[f32; 2]], foot: f32, top: f32, wall: Ink) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot,
        top,
        wall,
        look: Look::Blank,
    }
}

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 7] = [
    corners(MAIN),
    corners(FORWARD),
    corners(TOWER),
    corners(HALL),
    corners(PORCHES[0]),
    corners(PORCHES[1]),
    corners([-1192.6, 1613.6, -1187.3, 1618.9]),
];

static BLOCKS: [Block; 6] = [
    block(&PLANS[0], FOOT, EAVES, BRICK),
    block(&PLANS[1], FOOT, EAVES, BRICK),
    block(&PLANS[3], FOOT, HALL_EAVES, BRICK),
    block(&PLANS[4], FOOT, PORCH_EAVES[1], BRICK),
    block(&PLANS[5], FOOT, PORCH_EAVES[1], BRICK),
    block(&PLANS[2], FOOT, TOWER_BRICK, BRICK),
];

/// A tall window with a light over it, in a cream frame, under a fan of darker bricks. `u` is its middle.
fn window(s: &mut Scene, f: Face, u: f32, v: f32, [wide, high]: [f32; 2]) {
    let h = wide / 2.0;
    slab(
        s,
        WHITE,
        f,
        [u - h - 0.07, u + h + 0.07],
        [v, v + high + 0.07],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - h, u + h], [v + 0.06, v + high], 0.06);
    let light = v + high * 0.74;
    slab(s, WHITE, f, [u - h, u + h], [light - 0.05, light + 0.05], [0.06, 0.1]);
    slab(
        s,
        WHITE,
        f,
        [u - h, u + h],
        [v + high * 0.37 - 0.03, v + high * 0.37 + 0.03],
        [0.06, 0.09],
    );
    slab(
        s,
        WHITE,
        f,
        [u - 0.02, u + 0.02],
        [v + 0.06, light - 0.05],
        [0.06, 0.08],
    );
    let top = v + high + 0.07;
    prism(
        s,
        DARK_BRICK,
        f,
        &[
            [u - h - 0.08, top],
            [u + h + 0.08, top],
            [u + h + 0.2, top + 0.42],
            [u - h - 0.2, top + 0.42],
        ],
        [0.0, 0.03],
    );
}

/// Windows side by side over one stone sill.
fn windows(s: &mut Scene, f: Face, middle: f32, v: f32, size: [f32; 2], count: usize, every: f32) {
    let first = middle - (count - 1) as f32 * every / 2.0;
    for i in 0..count {
        window(s, f, first + i as f32 * every, v, size);
    }
    let half = (count - 1) as f32 * every / 2.0 + size[0] / 2.0 + 0.22;
    slab(s, STONE, f, [middle - half, middle + half], [v - 0.2, v], [0.0, 0.12]);
}
