//! The Collins-Odom-Strickland House, 1495 Second Street: a one-storey Victorian cottage of about 1880 on a bank at a corner,
//! with sawn ornament on every gable, a veranda round two sides and a bay window. A hall goes through it to a porch behind.
//!
//! `SITE` is square to the map: `u` is metres east of x 24 and `v` metres north of z 1875, so the side street is at the
//! foot of a plan and Second Street at its right. Places are `[u, v]`. Heights are above the lab's floor, 103.0 m above
//! sea level. Sources are in `docs/research/collins-odom-strickland-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self},
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q083-0756"],
    address: "1495 Second Street",
    evidence: &[
        Evidence {
            what: "Where the house stands, its roofs, eaves and chimneys, the porches' roofs, the ground, the drive, the walks and the shrubs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The gables, verandas, bay, doors, windows and ornament of all sides but the north",
            known: Known::Seen,
            from: "Seven photos of 1974 in the National Register nomination, and a photo on Wikimedia Commons of 2014",
        },
        Evidence {
            what: "The colours of the walls, trim, sashes and foundation",
            known: Known::Seen,
            from: "Photo by Blastoids on Wikimedia Commons, 2014, when the house was empty. It has a new roof since, and may have been painted",
        },
        Evidence {
            what: "The hall, the bay with its arch, the fireplaces, doors and mouldings of the rooms",
            known: Known::Seen,
            from: "Four photos of the inside of 1974 in the nomination, black and white",
        },
        Evidence {
            what: "Where the inner walls and doors are. They follow the roofs, chimneys and windows, as no plan was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The north side, the kitchen's fittings, the baths, the colours inside and most of the furniture",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(24.5, 1866.5),
    open_ground: false,

    cellars: Vec::new,
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: roofs::tops,

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        roofs::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

const FLOOR: f32 = 34.55;
const PORCH: f32 = 34.5;
/// The ceilings, and that of the kitchen, the bay and the small rooms behind.
const CEIL: f32 = 38.65;
const LOW: f32 = 37.42;
/// The flat ceiling of the veranda.
const SOFFIT: f32 = 37.66;
/// The foot of the walls, inside the bank.
const FOOT: f32 = 32.4;

const SIDING: Ink = C(0x8c9b94);
const LINE: Ink = C(0x6f7d77);
const CREAM: Ink = C(0xe0d7b6);
const SASH: Ink = C(0x6e1f27);
const GREEN: Ink = C(0x1f4742);
const WHITE: Ink = C(0xe3dfd3);
const BLACK: Ink = C(0x1f1d1c);
const BRICK: Ink = C(0x8a4a38);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(24.0, 1875.0, 0.0));

fn at(u: f32, v: f32) -> Vec2 {
    SITE.at(u, v)
}

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

fn on_map(places: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(places.iter().map(|&[u, v]| at(u, v).to_array()).collect())
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    SITE.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
