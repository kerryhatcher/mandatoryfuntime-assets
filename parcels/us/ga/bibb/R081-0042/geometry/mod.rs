//! 338 Poplar Street, the Greater Macon Chamber of Commerce since the start of 2023: one storey behind a dark front of
//! four wide bays, and two rooms without a roof at the back.
//!
//! Its own axes have `u` to the west along Poplar Street, and `v` in from there. Heights are above the lab's floor,
//! 103.0 m above sea level. Sources are in `docs/research/poplar-st-338.md`.

mod inside;
mod outside;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{house::Site, kit::Model, parcel::*, poplar_parks::beam},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0042"],
    address: "338 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, parapet, slope of the roof, and the walls of the two roofless rooms behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Solar panels and machines on the roof, and the rubble behind",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Front: four bays of glass, piers, cornice, sign, doors and the low fence",
            known: Known::Seen,
            from: "Photo on the contact page of maconchamber.com (2023)",
        },
        Evidence {
            what: "Sizes in the front, scaled from that photo and the measured walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A meeting room with a glass wall and door, dark chairs, white posts and shelves, grey walls, a concrete floor, and striped carpet in the next room",
            known: Known::Seen,
            from: "Interview by 41NBC, January 2023",
        },
        Evidence {
            what: "Where those rooms are, and every other room, door and piece of furniture",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The east and west walls",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(484.0, 347.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(PLAN), FLOOR)],
    doors: inside::doors,

    tops: || vec![(SITE.plan(PLAN), -0.6), (SITE.plan(BEHIND), -3.9)],

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Concrete, &SITE.plan(outside::PAVEMENT), 2);
        s.lay(tile, Mat::Dirt, &SITE.plan(BEHIND), 1);
    },
};

const FOOT: f32 = -8.4;
const FLOOR: f32 = -7.35;

/// The building, and the rooms without a roof behind it.
const PLAN: [f32; 4] = [-11.7, 0.0, 11.7, 21.5];
const BEHIND: [f32; 4] = [-11.7, 21.5, 11.7, 34.6];
const THICK: f32 = 0.4;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(484.1, 336.5, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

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
