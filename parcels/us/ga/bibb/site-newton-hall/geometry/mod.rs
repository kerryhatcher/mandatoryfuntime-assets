//! Newton Hall at Mercer University, which was Tattnall Square Baptist Church: a red brick church in the form of a cross with
//! a tower and spire at its corner, and the university's sign and steps at the corner of the street.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/mercer-quad.md`.

mod church;
mod corner;

use std::borrow::Cow;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look, Rows},
            kit::Model,
            outdoors::{self, rect, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Newton Hall, Mercer University",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges and roof slopes of every part, and the tower up to the tips of its gables",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Place of the sign wall, the steps at the corner and the machines north of the church",
            known: Known::Measured,
            from: "The same survey and photo",
        },
        Evidence {
            what: "North gable and porch: brick colour, five stepped stained-glass windows, round window, door and coping",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Mercer University Historic Quad North.jpg",
        },
        Evidence {
            what: "Tower, spire and west gable",
            known: Known::Seen,
            from: "Photos in Mercer's archive, 1950 to 1960, mercer_561_4995 and mercer_561_4996",
        },
        Evidence {
            what: "Words and panels of the sign wall, and the two metal towers in it",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Mercer University Historic Quad.jpg",
        },
        Evidence {
            what: "East gable, back wing, and windows of the addition behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Pictures in the stained glass, which are only patches of colour here",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    also: &[Vec2::new(-1224.0, 1640.0)],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1245.0, 1624.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&CHURCH).into_iter().chain(campus::tops(&FLAT)).collect(),

    contents: |s| {
        campus::draw_walls(s, &CHURCH);
        campus::draw(s, &FLAT, M(Mat::Roof));
        church::draw(s);
        corner::MODEL.draw(s);
        corner::draw(s);
    },
    ground: corner::paint,
};

const BRICK: Ink = C(0x9c3a2a);
const DARK_BRICK: Ink = C(0x7d2c20);
const CREAM: Ink = C(0xe4dfcf);
const FOOT: f32 = 34.5;

/// A part of the church under a gabled roof: its lowest x and z and its highest, its eaves, and its ridge.
struct Part {
    at: [f32; 4],
    eave: f32,
    ridge: f32,
}
const NAVE: Part = Part {
    at: [-1247.3, 1618.7, -1216.6, 1630.3],
    eave: 45.5,
    ridge: 52.4,
};
const CROSS: Part = Part {
    at: [-1243.3, 1614.6, -1232.7, 1632.3],
    eave: 46.2,
    ridge: 52.45,
};
const PORCH: Part = Part {
    at: [-1232.7, 1614.6, -1227.5, 1618.7],
    eave: 44.2,
    ridge: 47.3,
};
const WING: Part = Part {
    at: [-1249.2, 1632.8, -1232.6, 1641.8],
    eave: 44.9,
    ridge: 48.6,
};
const TOWER: [f32; 4] = [-1248.4, 1613.6, -1242.8, 1619.2];
const TOWER_BAND: f32 = 50.5;
const LINK: [f32; 4] = [-1247.3, 1630.3, -1243.3, 1632.8];
const APSE: [[f32; 2]; 6] = [
    [-1241.4, 1641.8],
    [-1239.6, 1643.5],
    [-1236.4, 1643.5],
    [-1234.6, 1641.8],
    [-1236.0, 1640.6],
    [-1240.0, 1640.6],
];
const BACK: [[f32; 2]; 6] = [
    [-1232.6, 1630.3],
    [-1232.6, 1648.7],
    [-1227.2, 1648.7],
    [-1227.2, 1652.0],
    [-1216.0, 1652.0],
    [-1216.0, 1630.3],
];

const fn block(plan: &'static [[f32; 2]], top: f32, look: Look) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot: FOOT,
        top,
        wall: BRICK,
        look,
    }
}

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 6] = [
    corners(NAVE.at),
    corners(CROSS.at),
    corners(PORCH.at),
    corners(WING.at),
    corners(TOWER),
    corners(LINK),
];

static CHURCH: [Block; 6] = [
    block(&PLANS[0], NAVE.eave, Look::Blank),
    block(&PLANS[1], CROSS.eave, Look::Blank),
    block(&PLANS[2], PORCH.eave, Look::Blank),
    block(&PLANS[3], WING.eave, Look::Blank),
    block(&PLANS[4], TOWER_BAND, Look::Blank),
    block(&APSE, WING.eave, Look::Blank),
];
static FLAT: [Block; 2] = [
    block(&PLANS[5], 43.7, Look::Blank),
    block(
        &BACK,
        52.2,
        Look::Rows(Rows {
            first: 40.6 - FOOT,
            storey: 3.9,
            wide: 1.1,
            high: 2.0,
            every: 3.1,
            frame: CREAM,
            ledge: Some(CREAM),
        }),
    ),
];
