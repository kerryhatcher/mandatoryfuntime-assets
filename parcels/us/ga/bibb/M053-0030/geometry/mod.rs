//! The Jerry Cowles Cottage, 4569 Rivoli Drive: a stuccoed Greek Revival house of 1830 with an Ionic porch, gable walls between
//! pairs of chimneys, and a balustrade along its eave. It stood on Walnut Street until it was taken apart after the Second
//! World War and built again here, with a wing on each side and a large room behind it to a pool.
//!
//! The old house is as the Historic American Buildings Survey drew it in 1936. `SITE` has its front left corner at `[0, 0]`: `u`
//! to the right along the front, and `v` inward. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/cowles-cottage.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            masonry::mass,
            outdoors,
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["M053-0030"],
    address: "4569 Rivoli Drive",
    evidence: &[
        Evidence {
            what: "The old house: its rooms, walls, doors, windows, porch, columns, entrance, cornice, balustrade and gable walls",
            known: Known::Measured,
            from: "Historic American Buildings Survey GA-14-27, three sheets of 1936. The house was moved since, piece by piece",
        },
        Evidence {
            what: "Where the house stands, the outlines, ridges, eaves and chimneys of all its parts, the ground and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "The pool, its terrace, the curved walls and hedges, the walk, the drive and the shrubs",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The hipped roof and brick floor of the porch, the dark shutters, and that the side lights and fan light are still there",
            known: Known::Seen,
            from: "Four photos by John J. McKay, Jr., of March 1971, in the National Register nomination",
        },
        Evidence {
            what: "The balustrade of today, the grey shingles and the white walls and chimneys",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Moulded cornices, centrepieces, mantels with gilt medallions, the arch in the hall",
            known: Known::Seen,
            from: "The National Register nomination of 1971 describes them. The arch is on the plan of 1936",
        },
        Evidence {
            what: "The rooms, doors and windows of the wings and of the part behind, which no source shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The furniture and the colours of all rooms",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-8284.0, 801.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-8268.0, 852.0),
    open_ground: false,

    cellars: grounds::cellars,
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

const FLOOR: f32 = 42.7;
const PORCH: f32 = 42.56;
/// The ceilings of the old house, twelve feet high, of the large room behind, and of the wings.
const CEIL: f32 = 46.35;
const LOW: f32 = 45.55;
/// The foot of the walls, inside the ground.
const FOOT: f32 = 40.8;

const STUCCO: Ink = C(0xe2ded0);
const TRIM: Ink = C(0xeae7dc);
const SHADE: Ink = C(0xbdb8a8);
const SHUTTER: Ink = C(0x1f2424);
const BLACK: Ink = C(0x1b1b1c);
const GILT: Ink = C(0xb08d3c);

const STEEL: Ink = C(0xaeb1b2);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-8272.56, 863.15, -34.3));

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
