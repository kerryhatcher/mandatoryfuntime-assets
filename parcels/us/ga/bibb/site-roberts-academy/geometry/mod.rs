//! Roberts Academy at Mercer University, 1027 Linden Avenue: a school of 2024 for children with dyslexia. A wing of two
//! storeys with eight classrooms on a corridor, and a low front with the lobby, the offices, the media center, the
//! cafeteria and its kitchen. The upper storey was left for later and cannot be reached.
//!
//! The rooms follow the floor and furniture plan that the school published, so places are given in pixels of that picture
//! at 42 to the inch (`at`). Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `notes/linden-avenue.md` in the research cache.

mod grounds;
mod inside;
mod plan;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self, post_plan},
            parcel::*,
            runs,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    // The same as that of the playing fields at 873 Linden Avenue, which has it.
    numbers: &[],
    address: "1027 Linden Avenue",
    evidence: &[
        Evidence {
            what: "Where the building stands, the drive, the playground and the car park",
            known: Known::Measured,
            from: "County aerial photo of 2025, in which it is being finished",
        },
        Evidence {
            what: "Every room, wall, door, window and stair, the furniture and the pieces of the playground",
            known: Known::Measured,
            from: "Floor and furniture plan by SP Design Group, published by the school in March 2024",
        },
        Evidence {
            what: "The height of the floor, the ground round it and the retaining wall",
            known: Known::Measured,
            from: "Grading plan C4.1 in the packet of the Planning and Zoning Commission of 27 February 2023",
        },
        Evidence {
            what: "The outside, the colours and the looks of the lobby, corridor, classrooms, media center, cafeteria, kitchen and meeting room",
            known: Known::Seen,
            from: "Photos by Sheridan Construction and The Den, 2024",
        },
        Evidence {
            what: "The heights of the roofs and ceilings, scaled from doors in the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The looks of the offices, store rooms, restrooms and stairs, and the shell of the upper storey",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1440.0, 1204.0),
    open_ground: true,

    cellars: || plan::floors().into_iter().map(|f| (area(f.plan), F)).collect(),
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: || {
        plan::roofs()
            .into_iter()
            .map(|(r, _, top)| (area(r), top))
            .chain([(area(grounds::CANOPY), F + 4.4)])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// The finished floor, 416.50 feet above sea level.
const F: f32 = 23.95;
const CEILING: f32 = F + 2.75;
/// Under the outer walls.
const FOOT: f32 = F - 1.6;

const BRICK: Ink = C(0x96503a);
const WHITE: Ink = C(0xe4e3dd);
const GREY: Ink = C(0x969890);
const DARK: Ink = C(0x2c2e31);
const PLASTER: Ink = C(0xd6d2c8);
const CREAM: Ink = C(0xdedac9);
const TILE: Ink = C(0xc9ccc8);
const STEEL: Ink = C(0xa9adaf);
const ORANGE: Ink = C(0xd9622b);

/// Metres in a pixel of the plan, at an eighth of an inch to the foot.
const SCALE: f32 = 0.058_06;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1505.02, 1171.05, 0.0));

/// A place on the plan as `[u, v]`.
fn on([x, y]: [f32; 2]) -> [f32; 2] {
    [x * SCALE, -y * SCALE]
}

/// The same on the map.
fn at(x: f32, y: f32) -> Vec2 {
    let [u, v] = on([x, y]);
    SITE.at(u, v)
}

/// The outline of a rectangle of the plan, `[x0, y0, x1, y1]`.
fn area([x0, y0, x1, y1]: [f32; 4]) -> Vec<[f32; 2]> {
    let ([u0, v1], [u1, v0]) = (on([x0, y0]), on([x1, y1]));
    wound(SITE.plan([u0, v0, u1, v1]))
}

/// A box over a rectangle of the plan.
fn cube(s: &mut Scene, ink: Ink, [x0, y0, x1, y1]: [f32; 4], y: [f32; 2]) {
    let ([u0, v1], [u1, v0]) = (on([x0, y0]), on([x1, y1]));
    SITE.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

/// A level sheet over a rectangle of the plan.
fn sheet(s: &mut Scene, ink: Ink, [x0, y0, x1, y1]: [f32; 4], y: f32, up: bool) {
    let ([u0, v1], [u1, v0]) = (on([x0, y0]), on([x1, y1]));
    SITE.level(s, ink, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, up);
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let floors = plan::floors();
    for f in &floors {
        // Where no other floor goes on, the edge is behind the wall's face.
        let mut r = f.plan;
        for (side, by) in [(0, 0.4), (1, 0.4), (2, -0.4), (3, -0.4)] {
            let (across, far) = (1 - side % 2, (side + 2) % 4);
            if !floors.iter().any(|o| {
                (o.plan[far] - f.plan[side]).abs() < 1.0
                    && o.plan[across] < f.plan[across + 2]
                    && o.plan[across + 2] > f.plan[across]
            }) {
                r[side] += by;
            }
        }
        m.floor(area(r), f.y, 0.22, f.mat, Mat::Concrete);
    }
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
