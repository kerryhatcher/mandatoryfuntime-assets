//! 509 Fifth Street, the old Schofield Iron Works: a row of brick shells behind a loading dock, some without a roof.
//!
//! The walls are square to the map here, so everything is placed by its position on the map, x and z. Heights are above
//! the lab's floor, 103.0 m above sea level. Sources are in `docs/research/fifth-st-509.md`.

mod ruins;
mod street;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0054"],
    address: "509 Fifth St",
    evidence: &[
        Evidence {
            what: "Walls, roofs and docks: where they are and how high",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Which roofs have fallen in, the trusses, the rubble, the vents and the skylight",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The north front: stepped purple parapet with a pale edge, plaster, roll-up door, steel posts, painted dock",
            known: Known::Seen,
            from: "A preservation thesis at the University of Georgia (2019), figure 20, and photos of the mast next door",
        },
        Evidence {
            what: "The other three fronts on Fifth Street, and every window and door in them",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The walls to the west and south",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Shape of the trusses, and what is under the roofs that are left",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(515.0, 396.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || ruins::ROOFS.iter().map(|r| (rect(r.0), r.1[0].max(r.1[1]))).collect(),

    contents: |s| {
        MODEL.draw(s);
        street::draw(s);
        ruins::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -8.6;
const EAST: f32 = 533.9;
const THICK: f32 = 0.4;
/// The four shells from north to south: the lines between them.
const LINES: [f32; 5] = [356.7, 371.2, 386.2, 403.4, 417.2];

/// The plan between two corners, `[x0, z0, x1, z1]`.
fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A side that looks east: its own axis runs north, so a place on it is `-z`.
fn east(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::X)
}

/// A side that looks west: a place on it is `z`.
fn west(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), -Vec3::X)
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    street::build(&mut m);
    ruins::build(&mut m);
    m
});

const RUST: Ink = C(0x5b4033);

/// A straight bar between two places.
fn bar3(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, thick: f32) {
    let along = (b - a).normalize();
    let side = if along.y.abs() > 0.99 {
        Vec3::X
    } else {
        along.cross(Vec3::Y).normalize()
    };
    ink(s, paint, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            along,
            side.cross(along).normalize(),
            Vec3::new(a.distance(b), thick, thick),
        )
    });
}

/// Something solid over a plan, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, rect(plan), low, high);
}
