//! 503 Fifth Street, at the corner of Poplar Street: a brick warehouse with three lofts on its top floor. The mast on
//! the roof carried the antenna of WWBS, a shortwave station that was on the air from 1998 to 2003.
//!
//! Its own axes have `u` to the north along Fifth Street, and `v` in from there. Heights are above the lab's floor,
//! 103.0 m above sea level. Sources are in `docs/research/fifth-st-503.md`.

mod lofts;
mod mast;
mod outside;
mod roof;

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
    numbers: &["R081-0055"],
    address: "503 Fifth St",
    evidence: &[
        Evidence {
            what: "Outline, roof, parapets, beams on the roof, height and place of the mast and its boom, platform",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Skylight, roof deck with the head of its stair, and machines on the roof",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Fifth Street side: windows, doors, frieze, painted-over sign, platform and stair",
            known: Known::Seen,
            from: "Photos by Mike Doughney (2014) and in the listings of Warehouse Lofts at newtownmacon.com (2019)",
        },
        Evidence {
            what: "Poplar Street side: piers, frieze and the upper windows. South side: the curve of the parapet",
            known: Known::Seen,
            from: "The same photos",
        },
        Evidence {
            what: "The mast's legs and bracing, the motor's box, the boom of two pipes and its four rods",
            known: Known::Seen,
            from: "Photos by Mike Doughney (2014)",
        },
        Evidence {
            what: "Three lofts of 1,200, 1,200 and 1,800 square feet, with their brick walls, posts, ducts, kitchens, skylight and pairs of windows",
            known: Known::Seen,
            from: "The listings of Warehouse Lofts at newtownmacon.com (2019)",
        },
        Evidence {
            what: "Where each loft is, its inner walls and doors, both stairs and the hall, fitted to the areas and the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Furniture. The photos show the lofts empty",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The west wall and its windows, and the lower windows on Poplar Street",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The floor at the platform's level and the basement are left out, behind shut doors",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(518.0, 349.0),
    open_ground: false,

    cellars: Vec::new,
    doors: lofts::doors,

    tops: || vec![(SITE.outline(&OUTLINE), 5.2)],

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
        roof::draw(s);
        mast::draw(s);
    },
    ground: |s, tile| s.lay(tile, Mat::RedPaver, &SITE.plan(outside::BRICKS), 2),
};

const FOOT: f32 = -8.9;
/// The platform and the floor behind it, the floor of the lofts, their ceiling, and the roof.
const FIRST: f32 = -5.2;
const LOFT: f32 = -0.35;
const CEILING: f32 = 3.3;
const ROOF: f32 = 3.6;
const DECK: f32 = 3.95;

const SOUTH: f32 = -7.85;
const NORTH: f32 = 7.85;
const WEST: f32 = 31.0;
const OUTLINE: [[f32; 2]; 4] = [[SOUTH, 0.0], [NORTH, 0.0], [NORTH, WEST], [SOUTH, WEST]];
/// How thick the outer walls are, and the plan of the space inside them.
const THICK: f32 = 0.4;
const INSIDE: [f32; 4] = [SOUTH + THICK, THICK, NORTH - THICK, WEST - THICK];

const CREAM: Ink = C(0xcfc8ae);
const BRICK: Ink = M(Mat::RedBrick);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(533.9, 348.75, -90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);
    roof::build(&mut m);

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
