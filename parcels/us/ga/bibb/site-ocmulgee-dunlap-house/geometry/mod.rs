//! The Dunlap House in Ocmulgee Mounds National Historical Park, a farm house of 1856 that is the park's residence, with its yard; the Dunlap
//! Mound south-west of it; and the earthwork that soldiers threw up in the woods in 1864.
//!
//! The house is in the places of `SITE`: `u` goes to the right along its front, `v` in from there. Heights are above the lab's
//! floor. Sources are in `docs/research/ocmulgee-mounds.md`.

mod grounds;

mod walls;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self, pieces, shrub},
            parcel::*,
            runs::{Fill, Hole, Kind, Leaf, Run, Side, spans},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Dunlap House, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The rooms, doors, windows, chimneys and porches, and where they are",
            known: Known::Measured,
            from: "The plan of the existing house in the National Park Service's Historic Structure Report of 2011, with the sizes in its text",
        },
        Evidence {
            what: "Where the house and its sheds stand, their roofs, the ground, the mound, the earthwork and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025",
        },
        Evidence {
            what: "The siding, sashes, screens, doors, floors and fireplaces",
            known: Known::Seen,
            from: "Photos in the same report",
        },
        Evidence {
            what: "The furniture, the fittings of the kitchen and baths, the heights of the ceilings, and the walls and doors of the sheds",
            known: Known::Guess,
            from: "",
        },
    ],
    also: &[Vec2::new(1437.2, -2081.8), Vec2::new(1443.9, -2076.6)],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1416.0, -2088.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || RUNS.iter().flat_map(Run::doors).collect(),

    tops: || walls::masses().into_iter().map(|(plan, _, top)| (plan, top)).collect(),

    contents: |s| {
        MODEL.draw(s);
        for run in RUNS.iter() {
            run.draw(s);
        }
        walls::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(1412.83, -2093.41, 131.0));
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(walls::runs);
static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    walls::build(&mut m);

    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});

const FLOOR: f32 = 18.35;
const CEIL: f32 = FLOOR + 3.5;
const FOOT: f32 = 17.1;
const WHITE: Ink = C(0xefeee8);
const PLASTER: Ink = C(0xd9cba6);
