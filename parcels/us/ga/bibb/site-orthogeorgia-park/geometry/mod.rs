//! OrthoGeorgia Park at Mercer, with Claude Smith Field: the stand round home plate with every row to walk on, both dugouts, the
//! front building with its passage, suites and press room, the wings with their covered walks, and the performance center of 2026.
//!
//! Places are in a frame on the point of home plate: `v` runs over the mound to the outfield, and `u` to the left field, which lies
//! to the east. The stand is the same on both sides to a few centimetres, and its arms go off at 45 degrees along the foul lines:
//! `t` runs along an arm and `w` away from the field. Heights are above the lab's floor, 103.0 m above sea level. The ground is
//! downtown's lidar grid, cut in [`level`] below the seats. Sources are in `notes/orthogeorgia-park.md` in the research cache.

mod center;
mod field;
mod front;
mod stand;

mod wings;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::{
        beam,
        stands::{runs, words},
    },
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        block, drum, sheet3,
    },
};
use crate::city::{
    Mat, Scene,
    world::{
        home::*,
        kit::{Model, wound},
        outdoors,
        parcel::*,
    },
};

pub static PARCEL: Parcel = Parcel {
    address: "OrthoGeorgia Park, Mercer University",
    evidence: &[
        Evidence {
            what: "Rows of the stand, their height and depth; the level behind them, dugouts, roofs and walls",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019), fitted to 0.1 m",
        },
        Evidence {
            what: "Aisles, chairs, benches, track, clay, grass, apron and fence",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Eight masts, the board and the screen behind the outfield: place and height",
            known: Known::Measured,
            from: "The same lidar",
        },
        Evidence {
            what: "Front building, wings with their walks, the board over the seats, dugout, fences of iron",
            known: Known::Seen,
            from: "Photos by Sheridan Construction, Street View of July 2019, and Google's 3D view",
        },
        Evidence {
            what: "Four suites, two open ones and a press room upstairs; offices behind the home dugout; restrooms",
            known: Known::Seen,
            from: "Description by Sheridan Construction, with photos of the hall and of a room with its long counter",
        },
        Evidence {
            what: "Performance center: plan and place",
            known: Known::Measured,
            from: "Google's 3D view from straight above, tied to the county aerial photo within 0.5 m",
        },
        Evidence {
            what: "Performance center: roofs, gables, windows, deck, yard with six machines",
            known: Known::Seen,
            from: "Google's 3D view, taken while it was being finished",
        },
        Evidence {
            what: "Performance center: cages, pitching lab, weights, team meeting room, recruiting lounge, offices and lockers of the coaches",
            known: Known::Seen,
            from: "Descriptions by Mercer University",
        },
        Evidence {
            what: "Where the rooms of all these lie, their stairs and what stands in them: no plan was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the performance center, and the ground between it and the stand, which was still being dug",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Stairs at the ends of the stand, rails and lamps in detail",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The point of home plate, and the angle of the frame.
pub const PLATE: Vec2 = Vec2::new(-1322.6, 2207.3);
const TURN: f32 = -27.25;
const U: Vec2 = Vec2::new(0.88902, -0.45787);
const V: Vec2 = Vec2::new(0.45787, 0.88902);
const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The level behind the rows, which goes on through the front building to the street.
const LEVEL: f32 = 34.58;
/// Where the arms end: to the left field, and to the right one.
const END: [f32; 2] = [32.0, 31.0];
/// How far the front wall of the seats is from the plate: at the middle, and from the foul lines.
const NEAR: f32 = 11.2;
const SIDE: f32 = 11.95;

fn at(u: f32, v: f32) -> Vec2 {
    PLATE + U * u + V * v
}
/// A place by an arm: `s` is 1 at the left field and -1 at the right one.
fn arm(s: f32, t: f32, w: f32) -> Vec2 {
    at(s * (t + w) * HALF, (t - w) * HALF)
}
fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
/// The way along an arm, and out from the field.
fn along(s: f32) -> Vec2 {
    (U * s + V) * HALF
}

fn frame(p: Vec2) -> [f32; 2] {
    [(p - PLATE).dot(U), (p - PLATE).dot(V)]
}
/// The side of a place, and where it is by the arm there.
fn by_arm(p: Vec2) -> [f32; 3] {
    let [u, v] = frame(p);
    [u.signum(), (u.abs() + v) * HALF, (u.abs() - v) * HALF]
}
fn turned(corners: Vec<Vec2>) -> Vec<[f32; 2]> {
    wound(corners.into_iter().map(Into::into).collect())
}
fn plan(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    turned(corners.iter().map(|&[u, v]| at(u, v)).collect())
}
fn strip(s: f32, [t0, t1]: [f32; 2], [w0, w1]: [f32; 2]) -> Vec<[f32; 2]> {
    turned(vec![arm(s, t0, w0), arm(s, t1, w0), arm(s, t1, w1), arm(s, t0, w1)])
}
/// How far behind the front of the seats a place is.
fn depth(p: Vec2) -> f32 {
    let [_, v] = frame(p);
    (by_arm(p)[2] - SIDE).max(-v - NEAR)
}
fn end(s: f32) -> f32 {
    END[usize::from(s < 0.0)]
}
/// Carry each slab to the centre of the 30 cm end wall. At the outer
/// face its grey edge would coincide with the brickwork.
fn end_wall(s: f32) -> f32 {
    end(s) - 0.15
}

pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance_squared(PLATE) > 60.0 * 60.0 {
        return natural;
    }
    let [s, t, w] = by_arm(p);
    let d = depth(p);
    if (12.1..end(s) + 0.4).contains(&t) && (12.3..18.8).contains(&w) {
        return natural.min(30.05);
    }
    if t < end(s) && d > 0.0 && w < 24.75 {
        let own = if t > 12.95 && w < 13.9 {
            30.9
        } else {
            stand::height(d) - 0.5
        };
        // In the front building and before it the level lies on the ground.
        return natural.min(if frame(p)[0].abs() < 10.3 && d > 6.0 {
            LEVEL
        } else {
            own
        });
    }
    natural
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    stand::build(&mut m);
    wings::build(&mut m);
    front::build(&mut m);
    center::build(&mut m);
    field::build(&mut m);
    m
});

static HOMES: [&Home; 5] = [&front::HOME, &center::HOME, &wings::EAST, &wings::WEST, &wings::OFFICE];
static MODELS: LazyLock<[Model; 5]> = LazyLock::new(|| HOMES.map(|h| h.model()));
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    HOMES.into_iter().zip(MODELS.iter())
}

static DETAIL: Detail = Detail {
    at: Vec2::new(-1328.0, 2193.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).collect(),

    tops: || homes().flat_map(|(h, _)| h.tops()).chain(stand::tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        stand::draw(s);
        wings::draw(s);
        front::draw(s);
        center::draw(s);
        field::draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
    },
    ground: |s, tile| {
        homes().for_each(|(h, _)| h.ground(s, tile));
        field::paint(s, tile);
    },
};
