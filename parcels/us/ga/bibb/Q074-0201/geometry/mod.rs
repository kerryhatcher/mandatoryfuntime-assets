//! The Cannonball House at 856 Mulberry Street: a white Greek Revival house of 1853 behind tall Ionic columns, with its
//! brick kitchen and quarters behind. A cannonball hit it in 1864.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. The house and the kitchen can be walked
//! into, but not the low rooms between them. Sources are in `docs/research/cannonball-house.md`.

mod grounds;
mod house;
mod rooms;

use std::{
    f32::consts::{FRAC_PI_4, TAU},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            home::Home,
            kit::Model,
            outdoors::{self, rect, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0201"],
    address: "856 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline of each part, eaves and roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, with the columns, the balcony, the fence and the cannon",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, and Vanishing Georgia, 2024",
        },
        Evidence {
            what: "Back of the brick quarters, and the back of the house over the low rooms",
            known: Known::Seen,
            from: "National Register photo of 1971, 71000249, negative 58-6",
        },
        Evidence {
            what: "East side of the main part",
            known: Known::Seen,
            from: "Old photo on the site of the Cannonball House",
        },
        Evidence {
            what: "Hedges of the garden",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "West side, the low rooms behind, the garden side of the quarters, and the rest of the grounds",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Two parlours at the left of a stair hall, and one room across the back",
            known: Known::Seen,
            from: "The text of the National Register nomination, 71000249",
        },
        Evidence {
            what: "The stair, the hall's mirror and a parlour's marble mantel",
            known: Known::Seen,
            from: "National Register photos of 1971, negatives 59-5 and 59-6",
        },
        Evidence {
            what: "The dining room and the brick kitchen",
            known: Known::Seen,
            from: "Photos on the site of the Cannonball House, looked at only",
        },
        Evidence {
            what: "Where the walls and doors inside are, the upper floors, and most furniture",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The low rooms behind the house are closed, as nothing shows them inside",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-421.0, 31.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-430.0, 10.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).collect(),

    tops: || {
        campus::tops(&BLOCKS)
            .into_iter()
            .chain(homes().flat_map(|(h, _)| h.tops()))
            .collect()
    },

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        house::PORCH.draw(s);
        house::draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const BOARDS: Ink = C(0xf1f1ec);
const WHITE: Ink = C(0xfafaf6);
const BRICK: Ink = C(0x8c4a38);
const BLACK: Ink = C(0x1b1d1f);
const PANE: Ink = C(0x39434c);
const ROOF: Ink = C(0x55585d);
const FOOT: f32 = 11.4;

/// Each part as its lowest x and z and its highest.
const MAIN: [f32; 4] = [-433.1, 5.5, -424.0, 15.8];
const BACK: [f32; 4] = [-432.2, 15.8, -425.4, 21.4];
const LOW_BACK: [f32; 4] = [-433.2, 21.4, -424.6, 26.0];
const LOW_SIDE: [f32; 4] = [-424.6, 18.4, -418.9, 25.8];
const QUARTERS: [f32; 4] = [-425.6, 29.0, -415.5, 34.3];
/// The porch before the main part, whose columns hold the same roof.
const PORTICO: [f32; 4] = [-433.3, 2.8, -423.8, 5.5];

/// The porch floor, and the underside of the beam that the columns hold.
const FLOOR: f32 = 14.1;
const BEAM: f32 = 20.1;
const EAVE: f32 = 21.8;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

const fn block(plan: &'static [[f32; 2]], top: f32, wall: Ink) -> Block {
    Block {
        plan: std::borrow::Cow::Borrowed(plan),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    }
}

static MODELS: LazyLock<[Model; 2]> = LazyLock::new(|| [rooms::HOUSE.model(), rooms::QUARTERS.model()]);
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    [&rooms::HOUSE, &rooms::QUARTERS].into_iter().zip(MODELS.iter())
}

/// The low rooms behind, which are closed.
static BLOCKS: [Block; 2] = [
    block(&corners(LOW_BACK), 16.4, BOARDS),
    block(&corners(LOW_SIDE), 17.6, BOARDS),
];

/// A wall of a part, seen from outside, with its middle at zero, and half its width.
fn side([x0, z0, x1, z1]: [f32; 4], out: Vec3) -> (Face, f32) {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let (at, half) = match out {
        Vec3::NEG_Z => ([x, z0], (x1 - x0) / 2.0),
        Vec3::Z => ([x, z1], (x1 - x0) / 2.0),
        Vec3::NEG_X => ([x0, z], (z1 - z0) / 2.0),
        _ => ([x1, z], (z1 - z0) / 2.0),
    };
    (Face::new(Vec3::new(at[0], 0.0, at[1]), out), half)
}

/// How far along a wall the place at `x` on the map is.
fn along(f: Face, x: f32) -> f32 {
    (x - f.at.x) * f.right.x
}
