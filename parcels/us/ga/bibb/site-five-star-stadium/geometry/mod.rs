//! Five Star Stadium at Mercer: the sunken field, both stands with every row to walk on, the press box, the concession stands, the
//! board over the bank, the gate on University Center Drive, and the Homer and Ruth Drake Field House, which can be walked into.
//!
//! Places are in the stadium's own frame: `a` along the field from the bank to the field house, and `b` across it from the main
//! stand to the press box. Heights are above the lab's floor, 103.0 m above sea level, or over the field where a name says so. The
//! ground is downtown's lidar grid, cut in [`level`] where it would come up through the turf and the seats. Sources are in
//! `notes/five-star-stadium.md` in the research cache.

mod buildings;
mod field;
mod field_house;
mod grounds;
pub mod stands;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    block, drum, ink,
};
use crate::{
    batch::contains,
    city::{
        Mat, Scene, letter,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
};

pub static PARCEL: Parcel = Parcel {
    address: "Five Star Stadium, Mercer University",
    evidence: &[
        Evidence {
            what: "Every row of both stands, its height and depth; the levels behind them; field, banks and drops",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019), rows fitted to 0.1 m",
        },
        Evidence {
            what: "Aisles, wheelchair places, orange seats, passages, stairs to the field",
            known: Known::Measured,
            from: "The same lidar, and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lines, numbers and words on the field",
            known: Known::Measured,
            from: "The county aerial photo of 2025. A newer picture has orange strips where the players stand",
        },
        Evidence {
            what: "Four masts, press box, concession stands, brick hall, gate and board: place and height",
            known: Known::Measured,
            from: "The same lidar",
        },
        Evidence {
            what: "Walls, windows and signs of the press box, the concession stands, the hall, the gate and the board; the screen behind the main stand",
            known: Known::Seen,
            from: "Photos on Mercer's athletics pages and by Sheridan Construction, the campus from a drone, and Google's 3D view",
        },
        Evidence {
            what: "Field house: outline, roofs, levels",
            known: Known::Measured,
            from: "The same lidar and photo",
        },
        Evidence {
            what: "Field house: pavilions with tall windows, balcony with columns, its pavers, rail and chairs, front to the street",
            known: Known::Seen,
            from: "Photos by Sheridan Construction, and Google's 3D view",
        },
        Evidence {
            what: "Treatment room: grey rubber floor, white and yellow-green walls, tables, bikes, the orange M",
            known: Known::Seen,
            from: "Two photos by Sheridan Construction",
        },
        Evidence {
            what: "Two locker rooms, weight, training and equipment rooms and a shop on the lower floor; offices, meeting rooms and a team meeting room on the main one",
            known: Known::Seen,
            from: "Descriptions on the athletics pages of Mercer University and by Sheridan Construction",
        },
        Evidence {
            what: "Where the rooms of the field house lie, its stairs, and what stands in the others: no plan was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What is under the main stand behind its brick wall, and the insides of the press box, the concession stands and the hall, which stay closed",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Details of the frames, rails and lamps",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    // The low stand, the press box, both concession stands, the hall, and the two that the map has for the field house.
    also: &[
        vec2(-1089.13, 2247.02),
        vec2(-1072.18, 2236.37),
        vec2(-1102.43, 2200.17),
        vec2(-1050.79, 2274.96),
        vec2(-1198.67, 2237.09),
        vec2(-1103.65, 2349.56),
        vec2(-1072.44, 2344.01),
    ],
    ..Parcel::EMPTY
};

/// The turf, above the lab's floor.
pub const FIELD: f32 = 29.8;
/// The levels behind the stands, over the turf.
const LEVEL: f32 = 4.5;
/// The angle of the frame, for a `Home`.
const TURN: f32 = 54.974;
const ALONG: Vec2 = Vec2::new(0.57394, 0.81890);
const ACROSS: Vec2 = Vec2::new(0.81890, -0.57394);
pub const CENTRE: Vec2 = Vec2::new(-1122.95, 2271.95);

fn at(a: f32, b: f32) -> Vec2 {
    CENTRE + ALONG * a + ACROSS * b
}
/// A place in the frame, with a height over the turf.
fn p3(a: f32, y: f32, b: f32) -> Vec3 {
    let p = at(a, b);
    Vec3::new(p.x, FIELD + y, p.y)
}
fn plan(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(corners.iter().map(|&[a, b]| at(a, b).into()).collect())
}
fn rect([a0, b0, a1, b1]: [f32; 4]) -> Vec<[f32; 2]> {
    plan(&[[a0, b0], [a1, b0], [a1, b1], [a0, b1]])
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
/// A block along the frame: from and to along the field, in height over the turf, and across.
fn cuboid(s: &mut Scene, paint: Ink, [a0, a1]: [f32; 2], [y0, y1]: [f32; 2], [b0, b1]: [f32; 2]) {
    block(
        s,
        paint,
        p3((a0 + a1) / 2.0, (y0 + y1) / 2.0, (b0 + b1) / 2.0),
        way(ALONG),
        Vec3::new(a1 - a0, y1 - y0, b1 - b0),
    );
}
/// A straight bar between two places.
pub fn beam(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, high: f32, wide: f32) {
    let along = (b - a).normalize_or(Vec3::X);
    let side = along
        .cross(if along.y.abs() > 0.99 { Vec3::X } else { Vec3::Y })
        .normalize();
    ink(s, paint, |t| {
        t.tilted_block(
            (a + b) / 2.0,
            along,
            side.cross(along).normalize(),
            Vec3::new(a.distance(b), high, wide),
        )
    });
}

/// The ground by the walls that hold up the levels, over the turf, at the foot of their outer side: below the slabs it lies as low.
fn below(a: f32, b: f32) -> Option<f32> {
    let p = Vec2::new(a, b);
    let near = |line: &[[f32; 2]]| outdoors::from_line(p, &line.iter().map(|&q| q.into()).collect::<Vec<_>>()) < 2.2;
    let between = |from: f32, to: f32, part: f32| from + (to - from) * part.clamp(0.0, 1.0);
    if a < -34.0 && b < 0.0 {
        near(&[[-50.4, -44.2], [-54.2, -67.6]])
            .then_some(0.2)
            .or((a < -45.2 && near(&[[-54.2, -67.6], [-43.8, -70.0]])).then(|| between(1.1, 3.4, (a + 54.0) / 10.0)))
    } else if a < -34.0 {
        let back = (a < -43.6 && near(&[[-54.6, 67.6], [-42.0, 70.4]])).then(|| between(0.5, 2.9, (a + 54.0) / 12.0));
        back.or(near(&[[-50.4, 44.2], [-53.6, 46.5]]).then_some(2.0))
            .or(near(&[[-53.6, 46.5], [-54.6, 67.6]]).then(|| between(3.2, 0.5, (b - 55.0) / 11.0)))
    } else {
        ((16.0..27.2).contains(&a) && near(&[[14.8, 69.6], [17.5, 67.4], [28.5, 66.6]])).then_some(0.35)
    }
}

/// The ground: the turf level between the stands, and what lies under seats and slabs kept below them.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance_squared(CENTRE) > 90.0 * 90.0 {
        return natural;
    }
    let (a, b) = ((p - CENTRE).dot(ALONG), (p - CENTRE).dot(ACROSS));
    let inside = |outline: &[[f32; 2]]| contains(outline, Vec2::new(a, b));
    if inside(&TURF) {
        return FIELD - 0.04;
    }
    // How far across, along the bend of the rows.
    let q = b.abs() + a * a / 596.0;
    // Between the end of the stand and the wall there the level goes on.
    if (49.3..51.3).contains(&a) && (48.6..51.4).contains(&q) {
        return FIELD + LEVEL - 0.06;
    }
    let wide = if q > 48.3 { 50.5 } else { 47.0 + (q - 38.9) * 0.36 } - 0.3;
    if a.abs() < wide && q > 38.4 && q < 53.0 {
        // At its ends it comes up sooner, so that nobody falls beside the slab.
        let up = if q > 47.6 && a.abs() > 48.6 {
            1.0
        } else {
            ((q - 49.5) / 2.5).clamp(0.0, 1.0)
        };
        return natural.min(FIELD - 0.04 + up * 4.28);
    }
    if a.abs() < 50.2 && (48.3..if b < 0.0 { 59.2 } else { 55.0 }).contains(&q) {
        return natural.min(FIELD + LEVEL - 0.02);
    }
    // The walk under the balcony, which the lidar does not see.
    if (72.4..77.0).contains(&a) && b.abs() < 16.5 {
        return natural.min(FIELD + 2.1);
    }
    // The low wall holds up the foot of the bank: in front of it the ground is level, and behind it no higher than its top.
    if a < -65.0 && outdoors::from_line(Vec2::new(a, b), &grounds::BANK.map(Vec2::from)) < 1.5 {
        let front = b < -18.6 || a < -73.0 && (a + 81.0) * 11.4 + (b + 7.0) * 8.0 < 0.0;
        return natural.min(FIELD + if front { -0.4 } else { 1.2 });
    }
    if SLABS.iter().any(|slab| inside(slab)) {
        return natural.min(FIELD + below(a, b).unwrap_or(LEVEL - 0.25).min(LEVEL - 0.25));
    }
    natural
}

/// The turf, up to the front walls of the stands.
#[rustfmt::skip]
const TURF: [[f32; 2]; 14] = [[-60.0, -28.5], [-55.5, -34.5], [-48.0, -37.0], [0.0, -40.0], [48.0, -37.0], [55.5, -34.5], [58.3, -31.0], [58.3, 30.5], [55.5, 34.5], [48.0, 37.0], [0.0, 40.0], [-48.0, 37.0], [-55.5, 34.0], [-60.0, 28.5]];
/// The parts of the levels that walls hold up.
const SLABS: [&[[f32; 2]]; 3] = [
    &[
        [-50.9, -44.3],
        [-54.2, -67.6],
        [-43.8, -70.0],
        [-35.6, -72.6],
        [-35.6, -46.0],
    ],
    &[
        [-50.2, 44.0],
        [-53.6, 46.5],
        [-54.6, 67.6],
        [-42.0, 70.4],
        [-39.6, 66.0],
        [-39.6, 45.0],
    ],
    &[
        [14.8, 69.6],
        [17.5, 67.4],
        [28.7, 66.8],
        [28.7, 62.2],
        [14.4, 62.2],
        [14.4, 69.8],
    ],
];

/// What was built by hand: both stands, the walls that hold up the levels, the gate, the posts of the board.
static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    stands::build(&mut m);
    grounds::build(&mut m);
    field::build(&mut m);
    m
});

static HOMES: [&Home; 10] = [
    &field_house::HOME,
    &buildings::PRESS,
    &buildings::WEST,
    &buildings::EAST,
    &buildings::HALL,
    &grounds::BOOTHS[0],
    &grounds::BOOTHS[1],
    &grounds::BOOTHS[2],
    &grounds::HOME,
    &field_house::BALCONY,
];
static MODELS: LazyLock<[Model; 10]> = LazyLock::new(|| HOMES.map(|h| h.model()));
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    HOMES.into_iter().zip(MODELS.iter())
}

static DETAIL: Detail = Detail {
    at: Vec2::new(-1168.0, 2303.5),
    open_ground: false,

    cellars: || field_house::HOME.cellars(),
    doors: || field_house::HOME.doors(),

    tops: || homes().flat_map(|(h, _)| h.tops()).chain(stands::tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        stands::draw(s);
        field::draw(s);
        grounds::draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
    },
    ground: |s, tile| {
        homes().for_each(|(h, _)| h.ground(s, tile));
        field::paint(s, tile);
        grounds::paint(s, tile);
    },
};
