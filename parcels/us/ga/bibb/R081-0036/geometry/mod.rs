//! The downtown visitors center of Macon, once the Trailways bus station, and the tire store that shares its lot.
//!
//! The lot is 486 Martin Luther King Jr. Boulevard, and the visitors center is number 450. The axes have `u` to the
//! south along the boulevard, and `v` in from there. The visitors center can be walked through; the tire store is
//! closed, for no photo shows its inside. Sources are in `docs/research/mlk-blvd-486.md`.

mod back;
mod canopy;
mod hall;
mod store;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::city::{
    world::{
        furniture::{chair, turned},
        house::Site,
        kit::Model,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "486 Martin Luther King Jr Blvd",
    numbers: &["R081-0036"],
    evidence: &[
        Evidence {
            what: "Outlines of all parts, the canopy and its curve, and the heights of the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front and north side of the visitors center: the curved wall, piano keys, pillar, windows and entrance",
            known: Known::Seen,
            from: "Photos at visitmacon.org and in The Jaxson, September 2022",
        },
        Evidence {
            what: "The hall: desk, timeline, brochures, ceiling, floor, shop, and which side each is on",
            known: Known::Seen,
            from: "Photos in The Jaxson, September 2022, and at visitmacon.org",
        },
        Evidence {
            what: "Front of the tire store and the letters on its south wall",
            known: Known::Seen,
            from: "Corners of photos at visitmacon.org and in The Jaxson",
        },
        Evidence {
            what: "Sizes and places of things in the hall, judged from the photos. The lobby was to be renewed in 2025",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The room for the film is in the round corner, behind the doors under the curved sign",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Everything behind the hall: restrooms, offices, passage and back door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Back and side walls of the tire store, with their garage doors",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(430.0, 265.0),
    open_ground: false,

    cellars: || {
        vec![
            (SITE.plan([IN[0], 0.0, IN[1], EAST - 0.2]), FLOOR),
            (canopy::room(), FLOOR),
        ]
    },
    doors: hall::doors,

    tops: || {
        vec![
            (SITE.plan([NORTH, 0.0, SOUTH, TALL]), 5.4),
            (SITE.plan([NORTH, TALL, 20.6, MID]), 1.2),
            (SITE.plan([10.3, MID, 20.1, EAST]), -0.9),
            (SITE.plan(store::FRONT), 0.0),
            (SITE.plan(store::REAR), 0.6),
            (SITE.plan(store::WING), 0.0),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        canopy::draw(s);
        hall::draw(s);
        back::draw(s);
        store::draw(s);
    },
    ground,
};

const FOOT: f32 = -7.4;
const FLOOR: f32 = -4.7;
const CEILING: f32 = -0.95;
/// The three parts of the visitors center, one behind the other: a tall one on the street, and two lower ones.
const NORTH: f32 = 10.9;
const SOUTH: f32 = 21.3;
const TALL: f32 = 21.5;
const MID: f32 = 51.9;
const EAST: f32 = 61.4;
/// The inner faces of the hall's long walls.
const IN: [f32; 2] = [11.2, 20.3];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(389.6, 238.0, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    canopy::build(&mut m);
    hall::build(&mut m);
    back::build(&mut m);
    store::build(&mut m);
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

/// A wall between two places with openings from and to along it, each with its foot and head.
fn wall(m: &mut Model, mat: Mat, [a, b]: [[f32; 2]; 2], thick: f32, y: [f32; 2], ways: &[[f32; 4]]) {
    m.wall(mat, SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), thick, y[0], y[1], ways);
}

/// A direction on the map from one in the building's own axes.
fn turn(d: Vec2) -> Vec2 {
    SITE.0.u * d.x + SITE.0.v * d.y
}

/// The face of a wall from `a` to `b` in the building's own axes, seen from its left. Along it `u` starts at one end.
fn face(a: Vec2, b: Vec2, out: f32) -> Face {
    let (p, q) = (SITE.at(a.x, a.y), SITE.at(b.x, b.y));
    let away = (q - p).normalize().perp();
    let away = Vec3::new(away.x, 0.0, away.y);
    let mark = SITE.at(8.0, 8.0) - p;
    let away = if away.dot(Vec3::new(mark.x, 0.0, mark.y)) > 0.0 {
        -away
    } else {
        away
    };
    let f = Face::new(Vec3::new(p.x, 0.0, p.y) + away * out, away);
    if f.right.dot(Vec3::new(q.x - p.x, 0.0, q.y - p.y)) > 0.0 {
        f
    } else {
        Face::new(Vec3::new(q.x, 0.0, q.y) + away * out, away)
    }
}

/// The ground round the building: the pavement under the canopy, and the lines of the stalls beside it.
fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &canopy::outline(5.7), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([5.3, 12.0, NORTH, 59.0]), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([5.0, -4.2, 36.0, 0.0]), 2);
    for i in 0..8 {
        let v = 37.0 + 2.75 * i as f32;
        s.lay(tile, Mat::YellowPaint, &SITE.plan([0.4, v, 5.0, v + 0.1]), 3);
    }
    for i in 0..5 {
        let (u, v) = (57.9 + 0.2, 9.8 + 2.75 * i as f32);
        s.lay(tile, Mat::YellowPaint, &SITE.plan([u, v, u + 4.8, v + 0.1]), 3);
        let v = 1.4;
        let u = 38.0 + 3.4 * i as f32;
        s.lay(tile, Mat::YellowPaint, &SITE.plan([u, v, u + 0.1, v + 7.0]), 3);
    }
}
