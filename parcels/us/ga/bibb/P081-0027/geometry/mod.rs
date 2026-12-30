//! The A.L. Miller schools, 2241 Montpelier Avenue: the girls' high school of 1930, a castle of brick and cast stone that has
//! been apartments since 2017; its gymnasium of the same year; and the junior high of 1950, whose own gymnasium burned in 2015.
//!
//! Each building has its own `Site`: `u` goes to the right along its front and `v` goes inward. Heights are above the lab's
//! floor, 103.0 m above sea level. Sources are in `docs/research/al-miller-schools.md`.

mod front;
mod grounds;
mod gym;
mod junior;
mod rooms;
mod school;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    batch::contains,
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            masonry::mass,
            outdoors,
            parcel::*,
            runs::{self, Fill, Hole, Kind, Leaf, Run, Side},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P081-0027"],
    address: "2241 Montpelier Avenue",
    evidence: &[
        Evidence {
            what: "The walls, rooms and stairs of the school of 1930 as they were in 2014",
            known: Known::Measured,
            from: "Plans of May 2014 by Lord Aeck Sargent in the National Register nomination, fitted to the lidar survey",
        },
        Evidence {
            what: "Roofs, parapets, towers and the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "All sides of the buildings, with their stone, windows and doors",
            known: Known::Seen,
            from: "Colour photos of 2014 in the nomination",
        },
        Evidence {
            what: "The lobby with its arches and tiles, the corridors, and the stage",
            known: Known::Seen,
            from: "Photos of the works in 2016 by Georgia Public Broadcasting, and photos of 2014 in the nomination",
        },
        Evidence {
            what: "The apartments: each old classroom is one here, and their furniture is our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-2010.0, 2009.0),
        Vec2::new(-2045.0, 2030.0),
        Vec2::new(-2080.0, 2050.0),
        Vec2::new(-1997.0, 1944.0),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1965.0, 1995.0),
    open_ground: false,

    cellars,
    doors: || {
        school::runs()
            .iter()
            .chain(&gym::runs())
            .chain(&junior::runs())
            .flat_map(Run::doors)
            .collect()
    },

    tops,

    contents: |s| {
        MODEL.draw(s);
        school::draw(s);
        front::draw(s);
        gym::draw(s);
        junior::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all = school::cellars();
    all.extend(
        junior::parts()
            .into_iter()
            .filter(|p| p.0[0] > -5.0)
            .map(|([u0, v0, u1, v1], _)| {
                (
                    area(&junior::SITE, [u0 + 0.15, v0 + 0.15, u1 - 0.15, v1 - 0.15]),
                    junior::FLOORS[0],
                )
            }),
    );
    all
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all = school::tops();
    all.push((area(&gym::SITE, [0.0, 0.0, gym::WIDE, gym::DEEP]), 58.0));
    all.extend(
        junior::parts()
            .into_iter()
            .map(|(r, high)| (area(&junior::SITE, r), high)),
    );
    all
}

const BRICK: Ink = M(Mat::RedBrick);
const STONE: Ink = C(0xcfc8b4);
const WORN: Ink = C(0xaba695);
const PALE: Ink = C(0xddd0ae);
const STEEL: Ink = C(0x3a3f42);
const WHITE: Ink = C(0xe8e5da);
const WOOD: Ink = C(0x3b2318);
const BLACK: Ink = C(0x1b1c1e);

fn area(site: &Site, r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(site.plan(r))
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, site: &Site, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    site.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Pine,
    panes: 0,
    back: true,
    left: false,
    open: false,
};

/// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that line.
/// Its openings are given by where they are along `u` or `v`, and by heights over `floor`.
fn wall(
    site: &Site,
    [a, b]: [[f32; 2]; 2],
    sides: [Side; 2],
    thick: f32,
    [foot, high, floor]: [f32; 3],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let axis = usize::from(a[0] == b[0]);
    // A single door is as wide as those of a school.
    let holes = holes
        .iter()
        .map(|&(ends, y, fill)| {
            let [p, q] = ends.map(|x| (x - a[axis]).abs());
            let more = if matches!(fill, Fill::Door(_)) { 0.075 } else { 0.0 };
            let (p, q) = (p.min(q) - more, p.max(q) + more);
            Hole {
                at: [p.min(q), p.max(q)],
                y: y.map(|y| floor + y),
                fill,
            }
        })
        .collect();
    Run {
        a: site.at(a[0], a[1]),
        b: site.at(b[0], b[1]),
        sides,
        thick: if thick < 0.25 {
            [thick * 0.44, thick * 0.56]
        } else {
            [thick / 2.0; 2]
        },
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes,
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    school::build(&mut m);
    gym::build(&mut m);
    junior::build(&mut m);

    grounds::build(&mut m);
    m
});
