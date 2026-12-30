//! 315 Poplar Street, at the corner of Fifth Street: a brick warehouse of about 1899 that has been the home of the
//! television station WMGT, "41 NBC", since 2000. Offices, sales and engineering are on the first floor, and the
//! newsroom and the studio on the second.
//!
//! Its own axes have `u` to the north along Fifth Street, and `v` in from there. Heights are above the lab's floor,
//! 103.0 m above sea level. Sources are in `docs/research/poplar-st-315.md`.

mod outside;
mod roof;
mod rooms;

mod windows;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{house::Site, kit::Model, outdoors, parcel::*, poplar_parks::beam},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0039"],
    address: "315 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline with its cut corner, the low roof, the stepped parapets, and the height of the mast",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Parking, dishes on the roof and beside it, machines behind, chimney and hedge",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Fifth Street side: windows, doors, awnings, piers and downpipe. North side: windows, brickwork, parapet, sign and mast",
            known: Known::Seen,
            from: "Photo of 2018 by Scott Fybush (fybush.com)",
        },
        Evidence {
            what: "Sizes of the windows and doors, scaled from that photo and the measured walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The Poplar Street side and the west side, which no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Newsroom and studio on the second floor; offices, sales and engineering on the first",
            known: Known::Seen,
            from: "The owner, December 2026. TV Technology, 2004, also has the newsroom, studio and control room on the second floor",
        },
        Evidence {
            what: "Where each room is, its size, doors and furniture, the stair, the lobby and the restroom",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the floors, from the windows, and of the ceilings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The company's offices on the second floor and a storeroom are left out, behind shut doors",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(518.0, 304.0),
    open_ground: false,

    cellars: || vec![(SITE.outline(&OUTLINE), FLOOR)],
    doors: rooms::doors,

    tops: || vec![(SITE.outline(&OUTLINE), 3.1)],

    contents: |s| {
        MODEL.draw(s);
        windows::draw(s);
        outside::draw(s);
        roof::draw(s);
    },
    ground: outside::ground,
};

const FOOT: f32 = -8.7;
/// The two floors, and the ceiling over each.
const FLOOR: f32 = -7.5;

const SECOND: f32 = -3.0;

/// Where the walls stop and the slope of the roof begins.
const EAVES: f32 = 0.98;

const SOUTH: f32 = -12.35;
const NORTH: f32 = 12.35;
const WEST: f32 = 30.8;
/// The corner that is cut off, from the north wall to the west one.
const CUT: [[f32; 2]; 2] = [[NORTH, 23.9], [6.85, WEST]];
const OUTLINE: [[f32; 2]; 5] = [[SOUTH, 0.0], [NORTH, 0.0], CUT[0], CUT[1], [SOUTH, WEST]];
/// How thick the outer walls are.
const THICK: f32 = 0.4;
/// The faces of the outer walls inside: south, north and west.
const INNER: [f32; 3] = [SOUTH + THICK, NORTH - THICK, WEST - THICK];
/// The old wall between the two halves of the building.
const MIDDLE: f32 = 13.9;

const CREAM: Ink = C(0xd9d0b8);
const BRICK: Ink = M(Mat::RedBrick);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(533.4, 303.75, -90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    windows::build(&mut m);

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
