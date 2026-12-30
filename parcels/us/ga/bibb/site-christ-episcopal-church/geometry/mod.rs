//! Christ Episcopal Church on Walnut Street, finished in 1852: Gothic Revival in brown plaster, with a square tower at the
//! front, the parish house of 1926 beside it, and a brick chapel behind.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/christ-episcopal-church.md`.

mod church;
mod grounds;
mod parish;

use std::{
    borrow::Cow,
    f32::consts::{FRAC_PI_4, SQRT_2, TAU},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, rect, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "538-566 Walnut Street",
    evidence: &[
        Evidence {
            what: "Outlines, eaves, ridges, the tower up to its battlements, and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front of the church and the tower",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Christ Episcopal Church (best).JPG, and the Historical Marker Database, 2011",
        },
        Evidence {
            what: "Sides of the church, its back, the front and west side of the parish house, and the link",
            known: Known::Seen,
            from: "National Register of Historic Places, 71000250, photos of 1970 and 1971",
        },
        Evidence {
            what: "East side of the parish house, the west side of the chapel, and the walls round the court",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours of the parish house and the chapel, which only grey photos show",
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
    at: Vec2::new(87.0, -170.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        church::draw(s);
        parish::draw(s);
        grounds::MODEL.draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// Plaster of the church, that of the parish house, and the pale stone of pinnacles and copings.
const PLASTER: Ink = C(0x9d8270);
const DARK: Ink = C(0x7d6a5d);
const TAN: Ink = C(0xb39d86);
const STONE: Ink = C(0xd2cabb);
const BRICK: Ink = C(0x96573f);
/// Roofs of painted metal.
const TIN: Ink = C(0x6f938e);
const GREEN: Ink = C(0x4d7760);
const FRAME: Ink = C(0xcfc9b6);
const LEADED: Ink = C(0x59676b);
const FOOT: f32 = -4.2;

/// Each part as its lowest x and z and its highest.
const NAVE: [f32; 4] = [79.4, -184.0, 95.3, -157.6];
/// The tower without the piers at its corners.
const TOWER: [f32; 4] = [84.65, -186.7, 89.75, -181.6];
const SACRISTY: [f32; 4] = [74.7, -159.0, 82.4, -152.6];
const PASSAGE: [f32; 4] = [92.4, -157.6, 97.0, -154.7];
const LINK: [f32; 4] = [97.0, -161.6, 109.6, -151.4];
const LINK_END: [f32; 4] = [95.3, -161.6, 97.0, -157.6];
/// The bay of the link with the door to the garden.
const BAY: [f32; 4] = [105.6, -162.7, 109.6, -161.6];
const PARISH: [f32; 4] = [109.6, -179.0, 124.6, -147.6];
const PARISH_EAST: [f32; 4] = [124.6, -157.4, 127.4, -147.6];
const SOUTH_WING: [f32; 4] = [108.4, -147.6, 119.6, -131.6];
const CHAPEL: [f32; 4] = [73.7, -147.2, 89.4, -134.8];
const CHAPEL_AISLE: [f32; 4] = [73.7, -134.8, 82.8, -132.9];
const CHAPEL_BACK: [f32; 4] = [76.0, -152.6, 88.0, -147.2];

const EAVES: f32 = 8.45;
const RIDGE: f32 = 11.95;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 13] = [
    corners(NAVE),
    corners(TOWER),
    corners(SACRISTY),
    corners(PASSAGE),
    corners(LINK),
    corners(LINK_END),
    corners(BAY),
    corners(PARISH),
    corners(PARISH_EAST),
    corners(SOUTH_WING),
    corners(CHAPEL),
    corners(CHAPEL_AISLE),
    corners(CHAPEL_BACK),
];
/// The three-sided end behind the altar.
static CHANCEL: [[f32; 2]; 6] = [
    [82.4, -157.6],
    [82.4, -154.4],
    [84.7, -152.6],
    [89.9, -152.6],
    [92.4, -154.4],
    [92.4, -157.6],
];

const fn block(plan: &'static [[f32; 2]], top: f32, wall: Ink) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    }
}

static BLOCKS: [Block; 14] = [
    block(&PLANS[0], EAVES, PLASTER),
    block(&PLANS[1], 22.6, PLASTER),
    block(&PLANS[2], 6.4, PLASTER),
    block(&PLANS[3], 4.6, PLASTER),
    block(&PLANS[4], 5.7, TAN),
    block(&PLANS[5], 5.7, TAN),
    block(&PLANS[6], 7.6, TAN),
    block(&PLANS[7], 7.9, TAN),
    block(&PLANS[8], 6.2, TAN),
    block(&PLANS[9], 5.0, TAN),
    block(&PLANS[10], 4.2, BRICK),
    block(&PLANS[11], 2.7, BRICK),
    block(&PLANS[12], 2.5, BRICK),
    block(&CHANCEL, 5.7, PLASTER),
];

/// A wall of a part, seen from outside, with its middle at zero.
fn side([x0, z0, x1, z1]: [f32; 4], out: Vec3) -> Face {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let at = match out {
        Vec3::NEG_Z => [x, z0],
        Vec3::Z => [x, z1],
        Vec3::NEG_X => [x0, z],
        _ => [x1, z],
    };
    Face::new(Vec3::new(at[0], 0.0, at[1]), out)
}

/// How far along a wall a place on the map is: its x on a north or south wall, its z on the others.
fn along(f: Face, place: f32) -> f32 {
    if f.right.x.abs() > 0.5 {
        (place - f.at.x) * f.right.x
    } else {
        (place - f.at.z) * f.right.z
    }
}

/// The two slopes of a roof between the walls of a part, with its ridge along x or along z, `lip` metres over the walls.
fn slopes(
    s: &mut Scene,
    paint: Ink,
    [x0, z0, x1, z1]: [f32; 4],
    (eave, ridge): (f32, f32),
    lengthwise: bool,
    lip: f32,
) {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let above = Vec3::new(x, 300.0, z);
    let half = if lengthwise { x1 - x0 } else { z1 - z0 } / 2.0;
    let drop = (ridge - eave) * lip / half;
    for way in [-1.0, 1.0] {
        let p = |end: f32, out: f32, y: f32| {
            if lengthwise {
                Vec3::new(x + way * out, y, end)
            } else {
                Vec3::new(end, y, z + way * out)
            }
        };
        let [a, b] = if lengthwise { [z0, z1] } else { [x0, x1] };
        sheet3(
            s,
            paint,
            &[
                p(a, half + lip, eave - drop),
                p(b, half + lip, eave - drop),
                p(b, 0.0, ridge),
                p(a, 0.0, ridge),
            ],
            above,
        );
        // Standing seams, which also give the roof its thickness at the eaves.
        let count = ((b - a) / 1.1) as usize;
        for i in 0..=count {
            let end = a + 0.03 + (b - a - 0.06) * i as f32 / count as f32;
            let (low, high) = (p(end, half + lip, eave - drop), p(end, 0.0, ridge));
            let line = (high - low).normalize();
            let flat = if lengthwise { Vec3::Z } else { Vec3::X };
            let mut up = line.cross(flat).normalize();
            if up.y < 0.0 {
                up = -up;
            }
            ink(s, paint, |batch| {
                batch.tilted_block((low + high) / 2.0, line, up, Vec3::new(low.distance(high), 0.1, 0.05))
            });
        }
    }
}

/// A pointed outline, from its left foot round to its right.
fn pointed(u: f32, half: f32, foot: f32, spring: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, spring, half * 1.6, 7))
        .chain([[u + half, foot]])
        .collect()
}
