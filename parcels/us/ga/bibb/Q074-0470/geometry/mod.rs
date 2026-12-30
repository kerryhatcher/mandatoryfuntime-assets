//! The Walton Building, 591 D.T. Walton Way: a brick building of 1887 under cream stucco, in the sharp corner where D.T.
//! Walton Way meets New Street, with its neon sign, the beds along it and the small brick park of 1982 on its north side.
//! It is empty, and closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/walton-building.md`.

mod grounds;
mod outside;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            facade::{self, Gap, Sash, brickwork, glazed},
            house::Site,
            kit::Model,
            outdoors::{self, rect},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0470", "Q074-0471"],
    address: "591 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the flat roof behind its walls, the chimneys, and the heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The sides to New Street, to the corner and to D.T. Walton Way: stucco, bands, cornice, windows, doors, awning frames, plaque and the neon sign",
            known: Known::Seen,
            from: "Photos by Duane and Tracy Marsteller of 20 November 2021 (hmdb.org, marker 186812) and by Historic Macon Foundation; places and sizes scaled from the measured heights, to about 0.4 m",
        },
        Evidence {
            what: "The park, its lawns, steps and benches, the beds with their brick edge, the street trees and the utility box",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025",
        },
        Evidence {
            what: "The side to the park, how high the park's walls are, and the door and part of two windows that a post hides in the photo of D.T. Walton Way",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modelled, as no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-315.0, 470.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(plan(), TOP)],

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// Its corners: north-west, south-west, south-east and north-east. The short side between the middle two looks at the crossing.
const CORNERS: [Vec2; 4] = [
    Vec2::new(-322.7, 462.85),
    Vec2::new(-322.7, 482.6),
    Vec2::new(-319.9, 482.6),
    Vec2::new(-306.5, 462.85),
];
const FOOT: f32 = 14.0;
/// The top of the walls, and the roof behind them.
const TOP: f32 = 25.1;
const ROOF: f32 = 24.15;

fn plan() -> Vec<[f32; 2]> {
    CORNERS.map(|p| p.to_array()).to_vec()
}

/// The map's axes as a site whose `v` is `-z`.
static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(0.0, 0.0, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    grounds::build(&mut m);
    m
});
