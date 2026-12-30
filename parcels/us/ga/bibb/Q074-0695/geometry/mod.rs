//! 505 Second Street: the old telephone exchange at the corner of Poplar Street, with great round arches of pink brick under a
//! wide eave, and its taller wing of brown brick beside it. It holds flats and offices.
//!
//! Its own axes have `u` to the north along Second Street, from the southern end of the wing to Poplar Street, and `v` in from
//! the street to the west. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/second-st-505.md`.

mod exchange;
mod wing;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0695"],
    address: "505 Second St",
    evidence: &[
        Evidence {
            what: "Outline, the heights of both roofs, of the walls round them and of what stands on them, and how far the eave stands out",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Both fronts of the corner: arches, windows, terracotta, granite, vents, eave, steps with their urns, hedges",
            known: Known::Seen,
            from: "Photos in the planning commission's packet of 4 December 2023, whose sketches give the lengths of both fronts, and KartaView photos of 30 December 2020, sequence 3396665",
        },
        Evidence {
            what: "The northern half of the wing's front",
            known: Known::Seen,
            from: "The edges of the same photos",
        },
        Evidence {
            what: "The southern half of the wing's front, and the walls at the back and the south",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: it is people's homes and offices, and no photo of its halls was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-3.0, 367.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([JOINT, 0.0, NORTH, WEST]), EAVE),
            (SITE.plan([0.0, 0.0, JOINT, WEST]), WING_TOP),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        exchange::draw(s);
        wing::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -0.8;
/// Where the wing meets the corner building, the wall on Poplar Street, and the wall at the back.
const JOINT: f32 = 15.7;
const NORTH: f32 = 30.05;
const WEST: f32 = 20.0;
const EAVE: f32 = 17.9;
const WING_TOP: f32 = 21.1;
/// The floor behind the front door, the middle of that, and how deep it stands in.
const FLOOR: f32 = 2.45;
const ENTRY: f32 = (JOINT + NORTH) / 2.0;
const DEEP: f32 = 0.95;
const HALF: f32 = 1.12;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(7.85, 382.15, -90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    exchange::steps(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

const DARK: Ink = C(0x1f2c2c);
const GLASS: Ink = C(0x5b6a74);

/// Sunk lines across a wall, but not over its openings.
fn joints(s: &mut Scene, paint: Ink, f: Face, [a, b]: [f32; 2], lines: &[f32], openings: &[Gap], round: f32) {
    for &y in lines {
        let mut cuts: Vec<[f32; 2]> = openings
            .iter()
            .filter(|o| y > o.foot - 0.05 && y < o.top() + round)
            .map(|o| {
                let up = (y - o.spring).max(0.0);
                let r = o.half + if o.rise > 0.1 { round } else { 0.02 };
                let half = if o.rise > 0.1 {
                    (r * r - up * up).max(0.0).sqrt()
                } else {
                    r
                };
                [o.u - half, o.u + half]
            })
            .collect();
        cuts.sort_by(|p, q| p[0].total_cmp(&q[0]));
        let mut from = a;
        for [low, high] in cuts.into_iter().chain([[b, b]]) {
            if low - from > 0.03 {
                slab(s, paint, f, [from, low], [y - 0.02, y + 0.02], [0.0, 0.006]);
            }
            from = from.max(high);
        }
    }
}
