//! The long building of the Lofts at Capricorn, behind the pool of 520 Martin Luther King Jr. Boulevard: 48 apartments
//! on four floors, with the lower court and the lawn before it.
//!
//! It stands on the same parcel as `mlk_blvd_520`, which has the number. Its own axes have `u` to the south along the
//! side to the pool, and `v` in from there, to the east. Sources are in `docs/research/mlk-blvd-520-east.md`.

mod inside;
mod outside;

mod yard;

use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use super::{
    mlk_blvd_520::{
        flats::{Flat, Plan},
        panels, roof,
    },
    st_joseph_church::shapes::{
        Ink::{C, M},
        *,
    },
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
    address: "520 Martin Luther King Jr Blvd, building 4",
    evidence: &[
        Evidence {
            what: "Outline, and the height and slope of the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Where the bays of the east side stand forward",
            known: Known::Measured,
            from: "OpenStreetMap outline, moved to fit the lidar survey, to about 0.7 m",
        },
        Evidence {
            what: "Corridor, stairs, lift, passages, and the order of the apartments",
            known: Known::Seen,
            from: "The floor plates on the interactive map at loftsatcapricorn.com, stretched by 4.5% to the measured length",
        },
        Evidence {
            what: "Side to the pool, the court, the grills and the lawn",
            known: Known::Seen,
            from: "Panoramas in the virtual tour at loftsatcapricorn.com, April 2024, and photos in its gallery",
        },
        Evidence {
            what: "Rooms of each type of apartment",
            known: Known::Seen,
            from: "Drawings of plans A1 and B1 at loftsatcapricorn.com, simplified",
        },
        Evidence {
            what: "Which plan each apartment has, from its outline",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the floors, taken from the front building's and the measured roof",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "East side and both ends, drawn like the side to the pool",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Finishes of the corridors, stairs and lobbies, and the ways out of the stairs",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(437.0, 385.0),
    open_ground: false,

    cellars: || {
        inside::ground_plans()
            .into_iter()
            .map(|r| (SITE.plan(r), FLOORS[0]))
            .collect()
    },
    doors: || {
        inside::doors()
            .into_iter()
            .chain(FLATS.iter().map(|f| f.door()))
            .collect()
    },

    tops: || vec![(SITE.plan([-0.4, -0.4, LONG + 0.4, DEEP + 0.4]), 8.35)],

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
        yard::draw(s);
    },
    ground: yard::ground,
};

const FOOT: f32 = -6.9;
/// The four floors, and the ceiling over each.
const FLOORS: [f32; 4] = [-5.2, -2.0, 1.2, 4.4];
const CEILINGS: [f32; 4] = [-2.35, 0.85, 4.05, 7.1];
/// The top of the brick, and the underside of the roof.
const BASE: f32 = -2.35;
const SOFFIT: f32 = 7.2;

const LONG: f32 = 64.3;
const DEEP: f32 = 19.35;
const THICK: f32 = 0.2;

/// How far in the walls between the bays are, on each side.
const SHY: f32 = 0.75;
const SHY_BACK: f32 = 18.6;

const NORTH_STAIR: f32 = 2.93;
const SOUTH_STAIR: f32 = 61.4;
/// The passage from the pool, and across the corridor the lift with its closets and the lobby.
const PASSAGE: [f32; 2] = [30.3, 32.85];
const LIFT: [f32; 2] = [27.2, 29.9];
const LOBBY: [f32; 2] = [29.9, 33.4];

/// Each apartment on a floor: the last figures of its number, and from and to along the building. The first six look
/// to the pool and the lawn, and the others to the car park.
const WEST: [(usize, [f32; 2]); 6] = [
    (38, [2.93, 12.0]),
    (36, [12.0, 21.2]),
    (34, [21.2, 30.3]),
    (32, [32.85, 41.8]),
    (30, [41.8, 51.0]),
    (28, [51.0, LONG]),
];
const EAST: [(usize, [f32; 2]); 6] = [
    (41, [0.0, 8.9]),
    (39, [8.9, 18.1]),
    (37, [18.1, 27.2]),
    (35, [33.4, 42.1]),
    (33, [42.1, 51.4]),
    (31, [51.4, 61.4]),
];
/// How much of an apartment's front stands back, at its bedroom.
const BACK_PART: f32 = 3.3;
/// Where the south one's bay ends.
const LAST_BAY: f32 = 60.6;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(428.0, 352.9, 90.0));

static FLATS: LazyLock<Vec<Flat>> = LazyLock::new(|| {
    let (south, east) = (SITE.0.u, SITE.0.v);
    let mut all = Vec::new();
    for (i, (&floor, &ceiling)) in FLOORS.iter().zip(&CEILINGS).enumerate() {
        let mut add = |number: usize, frame: Frame, plan: Plan, wide: f32, near: f32| {
            let number = 100 * (i + 1) + number;
            let id = Box::leak(format!("loft_4_{number}").into_boxed_str());
            let label = Box::leak(format!("Apartment 4-{number}").into_boxed_str());
            all.push(Flat {
                frame,
                plan,
                wide,
                near: [near; 2],
                floor,
                ceiling,
                id,
                label,
            });
        };
        let back = SHY + THICK;
        for (number, [a, b]) in WEST {
            if number == 28 {
                add(
                    number,
                    Frame {
                        origin: SITE.at(a, 0.0),
                        u: south,
                        v: east,
                    },
                    Plan::B1,
                    b - a - 0.12,
                    if i == 3 { back } else { THICK },
                );
            } else {
                add(
                    number,
                    Frame {
                        origin: SITE.at(b, 0.0),
                        u: -south,
                        v: east,
                    },
                    Plan::A1,
                    b - a,
                    back,
                );
            }
        }
        for (number, [a, b]) in EAST {
            let a = if number == 41 { 0.12 } else { a };
            add(
                number,
                Frame {
                    origin: SITE.at(a, DEEP),
                    u: south,
                    v: -east,
                },
                Plan::A1,
                b - a,
                back,
            );
        }
    }
    all
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    for flat in FLATS.iter() {
        flat.build(&mut m);
    }
    yard::build(&mut m);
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
