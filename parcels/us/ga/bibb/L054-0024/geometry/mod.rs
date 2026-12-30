//! Villa Albicini, 150 Tucker Road: a small Baroque villa of the 1920s by Hentz, Reid and Adler, finished by Philip Shutze,
//! with its walled gardens.
//!
//! In `SITE`, `u` runs along the front to the right as seen from the street, from the middle of the front door, and `v` in
//! from the front wall. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/villa-albicini.md`.

mod front;
mod garden;
mod grounds;
mod inside;
mod plan;
mod roofs;

use std::{
    f32::consts::{PI, TAU},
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
            facade::{Gap, brickwork},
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
    numbers: &["L054-0024"],
    address: "150 Tucker Road",
    evidence: &[
        Evidence {
            what: "The outline of the house, its roofs, eaves and chimneys, the ground, the hedges, beds, pool, drive, walls and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front with its porticoes, stair, windows and ornament, the back, the north side, the gates and the garden's walls",
            known: Known::Seen,
            from: "Photos of the sale in October 2026, of 2021 by Infrogmation on Wikimedia Commons, and of the National Register nomination in 1971; scaled by the lidar",
        },
        Evidence {
            what: "How the main rooms connect, and which way each lies from the round hall",
            known: Known::Seen,
            from: "The National Register nomination of 1974 describes them, and the photos of 2026 look from room to room",
        },
        Evidence {
            what: "The looks of the halls, the living room, dining room, sun parlor, pantry, kitchen, stair, one bedroom and two baths",
            known: Known::Seen,
            from: "Photos of the sale in October 2026, and older ones in a book",
        },
        Evidence {
            what: "The sizes of the rooms, and where the walls between them are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The breakfast room, the service room, the second bedroom, and the whole upper floor but for its windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The south side of the house, the inside of the garage, and the garden wall on the south of the lawn",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-8637.0, 1262.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: roofs::tops,

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        front::draw(s);
        roofs::draw(s);

        garden::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

const FLOOR: f32 = 45.1;
/// The sun parlor is three steps down.
const PARLOR: f32 = 44.58;
const TOP: f32 = 48.55;
const PORTICO: f32 = 45.03;
const FOOT: f32 = 43.0;
/// The tops of the walls under the eaves: those of the front, the wings and the upper storey.
const HIGH: f32 = 50.05;
const LOW: f32 = 48.3;
const ATTIC: f32 = 51.85;
/// The ceilings of the front rooms start to curve here, and those of the wings are here.
const CORNICE: f32 = 48.5;
const CEILING: f32 = 48.1;
/// The middle of the round hall, and its radius.
const ROUND: [f32; 2] = [0.0, 8.9];
const RADIUS: f32 = 1.95;

const ROSE: Ink = C(0xc79b86);
const STUCCO: Ink = C(0xb7a08f);
const CREAM: Ink = C(0xe0d0a4);
const SHADOW: Ink = C(0xb9a678);
const RUST: Ink = C(0xb35c3e);
const WHITE: Ink = C(0xe6e2d8);
const BLACK: Ink = C(0x1d1f20);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-8644.54, 1264.22, 83.5));

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);
    front::build(&mut m);

    garden::build(&mut m);
    grounds::build(&mut m);
    m
});

/// A straight bar between two places, at any slope: how wide and how high it is.
fn beam(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, [wide, tall]: [f32; 2]) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize_or(Vec3::X) * wide / 2.0;
    let up = side.cross(along).normalize() * tall / 2.0;
    let around = [side + up, side - up, -side - up, up - side];
    for i in 0..4 {
        let (p, q) = (around[i], around[(i + 1) % 4]);
        sheet3(s, paint, &[a + p, b + p, b + q, a + q], a + (p + q) * 1000.0);
    }
    for (end, way) in [(a, -1.0), (b, 1.0)] {
        sheet3(s, paint, &around.map(|p| end + p), end + along * way * 500.0);
    }
}

/// A baluster of stone, as fat as a jar near its foot.
fn baluster(s: &mut Scene, paint: Ink, p: Vec2, y: f32, tall: f32) {
    let k = tall / 0.62;
    let shape = [
        (0.0, 0.085),
        (0.05, 0.085),
        (0.07, 0.045),
        (0.12, 0.06),
        (0.22, 0.1),
        (0.32, 0.075),
        (0.47, 0.04),
        (0.52, 0.045),
        (0.55, 0.08),
        (0.62, 0.08),
    ]
    .map(|(h, r)| (y + h * k, r));
    lathe(s, paint, p.to_array(), &shape, 8, 0.0);
}

fn ball(s: &mut Scene, paint: Ink, p: Vec2, y: f32, r: f32) {
    lathe(
        s,
        paint,
        p.to_array(),
        &[
            (y, r * 0.5),
            (y + r * 0.12, r * 0.5),
            (y + r * 0.2, r * 0.3),
            (y + r * 0.45, r * 0.7),
            (y + r * 0.85, r * 0.97),
            (y + r * 1.2, r),
            (y + r * 1.6, r * 0.9),
            (y + r * 1.95, r * 0.6),
            (y + r * 2.15, 0.02),
        ],
        14,
        0.0,
    );
}
