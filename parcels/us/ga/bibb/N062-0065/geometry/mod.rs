//! The William and Jane Levitt House, 3720 Overlook Drive: a long, low house of 1952 by the Macon architect Bernard Webb.
//! It lies on a slope below the street in three levels, a few steps apart, with glass walls to its courts and patios and
//! piers of flat yellow stone that go on from the outside to the inside.
//!
//! The rooms follow the architect's plan, so places in `plan` are given in pixels of that picture (`at`). `SITE` has `u` to
//! the east and `v` to the north. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/levitt-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self, post_plan},
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["N062-0065"],
    address: "3720 Overlook Drive",
    evidence: &[
        Evidence {
            what: "The ridges and eaves of the roofs, the ground, the drive and where the tall trees stand",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Every room, wall, door, window, pier, cupboard and fixture, and how the rooms connect",
            known: Known::Measured,
            from: "The architect's floor plan in the National Register nomination of 2015, scaled to the lidar, to about 0.3 m. The carport was built deeper than drawn",
        },
        Evidence {
            what: "The outside on every side, the looks of every room, the kinds of furniture, the patios, the deck and the plants",
            known: Known::Seen,
            from: "The 36 photos of the National Register nomination, 2015; heights scaled from the measured ones, to about 0.15 m",
        },
        Evidence {
            what: "The bridge, the creek and the small house on stilts",
            known: Known::Seen,
            from: "Site map and photos 12 to 14 of the nomination; the creek's line is the lowest ground in the lidar. Good to about 2 m",
        },
        Evidence {
            what: "The basement's walls, as it is only known to be full, unfinished, with a stair, a concrete floor and block walls, and once a workshop. Here it lies under the living room, the hall and the den",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The half bath with the washing machines, the main bath's shower and the back of the bath of the lowest level",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The painting on the closet doors by the kitchen, which is drawn here as leaves and flowers of our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-5985.5, 578.0),
    open_ground: false,

    cellars: plan::cellars,
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: || {
        roofs::blocks()
            .into_iter()
            .map(|(plan, _, top)| (plan, top))
            .chain(roofs::shelters())
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        roofs::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// The floors: the entry, dining room and kitchen; the living room, den and main bedroom; the two bedrooms at the end; and
/// the basement.
const TOP: f32 = 52.6;
const MID: f32 = 52.1;
const LOW: f32 = 51.5;
const BASE: f32 = 49.6;
/// Under the walls.
const FOOT: f32 = 48.8;
/// The low boarded ceiling between the piers, and the flat ones.
const SOFFIT: f32 = 54.72;
const CLOTH: f32 = 55.5;

const OCHRE: Ink = C(0xc79a45);
const RED: Ink = C(0x6e2822);
const BEAM: Ink = C(0x5a211d);
const STONES: [Ink; 4] = [C(0xb99f72), C(0xa88b5f), C(0xc7b083), C(0x9d8259)];
const DUSK: Ink = C(0x4b4340);
const TEAL: Ink = C(0x1f6272);
const LIME: Ink = C(0x8c9327);
const OLIVE: Ink = C(0x87883a);
const HALL: Ink = C(0xae8437);
const GRASS: Ink = C(0x8e7f63);
const BRICK_RED: Ink = C(0xa8432a);
const TANGERINE: Ink = C(0xbd5a22);
const CEDAR: Ink = C(0x7d4524);
const BLACK: Ink = C(0x2b2523);
const STEEL: Ink = C(0x9a9c9e);
const PALE: Ink = C(0xe7e3da);

/// Metres in a pixel of the plan.
const SCALE: f32 = 0.0247;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-5999.0, 585.0, 0.0));

/// A place on the plan, `x` to the north and `y` to the east, as `[u, v]`.
fn on([x, y]: [f32; 2]) -> [f32; 2] {
    [(y - 324.9) * SCALE, (x - 29.6) * SCALE]
}

/// The same on the map.
fn at(x: f32, y: f32) -> Vec2 {
    let [u, v] = on([x, y]);
    SITE.at(u, v)
}

/// The outline of a rectangle of the plan, `[x0, y0, x1, y1]`.
fn area([x0, y0, x1, y1]: [f32; 4]) -> Vec<[f32; 2]> {
    let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
    wound(SITE.plan([u0, v0, u1, v1]))
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for f in plan::floors() {
        m.floor(f.plan, f.y, 0.22, f.mat, Mat::Bark);
    }
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
