//! 520 Martin Luther King Jr. Boulevard: the front building of the Lofts at Capricorn, with its clubhouse, gym and
//! twelve apartments, and the pool behind it.
//!
//! Its own axes have `u` to the south along the boulevard, and `v` in from there. Heights are above the lab's floor,
//! 103.0 m above sea level. Sources are in `docs/research/mlk-blvd-520.md`.

mod club;
pub mod flats;
mod outside;
pub mod panels;
mod pool;
pub mod roof;
pub mod stairs;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        house::Site,
        kit::{Frame, Model},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0046"],
    address: "520 Martin Luther King Jr Blvd",
    evidence: &[
        Evidence {
            what: "Outline, height and slope of the roof, the pool and its terrace",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Bays, stairs, lift, corridors, and the line round each apartment",
            known: Known::Measured,
            from: "The floor plates on the interactive map at loftsatcapricorn.com, moved to fit the lidar survey",
        },
        Evidence {
            what: "Boulevard side",
            known: Known::Seen,
            from: "Photo in The Jaxson, September 2022",
        },
        Evidence {
            what: "Side to the pool, and the pool terrace",
            known: Known::Seen,
            from: "Panoramas in the virtual tour at loftsatcapricorn.com, April 2024",
        },
        Evidence {
            what: "Clubhouse and gym: rooms, doors, finishes and furniture",
            known: Known::Seen,
            from: "Panoramas in the virtual tour at loftsatcapricorn.com, April 2024",
        },
        Evidence {
            what: "Rooms of each type of apartment",
            known: Known::Seen,
            from: "Drawings of plans A1, B1 and B2 at loftsatcapricorn.com, simplified",
        },
        Evidence {
            what: "Which plan each apartment has, from its outline and its area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the floors, scaled from the photo of the front",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The leasing office behind the clubhouse, the room beside the bar, and the way out of the north stair",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "North side below the roof, and the finishes of the stairs and corridors",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(400.0, 367.0),
    open_ground: false,

    cellars: || {
        INSIDE_AT_GROUND
            .iter()
            .map(|&r| (SITE.plan(r), FLOORS[0]))
            .chain([(SITE.outline(&pool::BASIN), pool::BOTTOM)])
            .collect()
    },
    doors: club::doors,

    tops: || vec![(SITE.plan([0.0, -0.4, LONG, DEEP + 0.4]), 10.3)],

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
        roof::draw(s);

        pool::draw(s);
    },
    ground: pool::ground,
};

const FOOT: f32 = -5.6;
/// The four floors, and the ceiling over each.
const FLOORS: [f32; 4] = [-4.75, 0.0, 3.2, 6.4];
const CEILINGS: [f32; 4] = [-0.35, 2.85, 6.05, 9.1];
/// The top of the brick, and the underside of the roof.
const BASE: f32 = -0.35;
const SOFFIT: f32 = 9.2;

const LONG: f32 = 24.6;
const DEEP: f32 = 19.3;
/// How thick the outer walls and the walls between apartments are.
const THICK: f32 = 0.2;

/// The floor inside at the ground, in pieces.
const INSIDE_AT_GROUND: [[f32; 4]; 3] = [
    [0.1, 1.0, LONG - 0.1, 18.4],
    [3.5, 18.4, 9.2, DEEP - 0.1],
    [12.4, 18.4, LONG - 0.1, DEEP - 0.1],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(389.95, 355.2, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    roof::build(&mut m);
    pool::build(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

/// The same, but only seen.
fn show(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.show(mat, SITE.plan(plan), low, high);
}

/// An inner wall from `a` to `b` on a frame, with openings from and to along it, and their heads.
pub fn inner(
    m: &mut Model,
    frame: &Frame,
    mat: Mat,
    [a, b]: [[f32; 2]; 2],
    thick: f32,
    [low, high]: [f32; 2],
    ways: &[[f32; 3]],
) {
    let from = if a[0] == b[0] { a[1] } else { a[0] };
    let ways: Vec<_> = ways.iter().map(|w| [w[0] - from, w[1] - from, low, w[2]]).collect();
    m.wall(mat, frame.at(a[0], a[1]), frame.at(b[0], b[1]), thick, low, high, &ways);
}
