//! 523 Poplar Street: the yard between the old salon and the corner block on Third Street, where cars park.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. Sources are in
//! `docs/research/poplar-st-523.md`.

use glam::{IVec2, Vec2, Vec3};

use crate::city::{
    world::{
        outdoors::{fence, rect, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "523 Poplar St",
    numbers: &["R073-0343"],
    evidence: &[
        Evidence {
            what: "Lines of the yard, the strip of grass, the fence behind, the open gate, and the units on the ground",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Where cars stand",
            known: Known::Seen,
            from: "The same aerial photo. They are what stood there on one day",
        },
        Evidence {
            what: "Make and height of the fence and of the gate",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(133.0, 285.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground,
};

const YARD: [f32; 4] = [128.15, 256.2, 139.3, 299.0];
const GRASS: [f32; 4] = [129.15, 263.5, 130.4, 286.5];
const FENCE: [Vec2; 2] = [Vec2::new(121.0, 256.1), Vec2::new(131.9, 256.1)];
/// The gate stands open against the wall of 535.
const GATE: [Vec2; 2] = [Vec2::new(128.3, 298.4), Vec2::new(129.1, 294.9)];
const CARS: [(Vec2, f32); 4] = [
    (Vec2::new(136.2, 276.8), 90.0),
    (Vec2::new(136.4, 280.4), 270.0),
    (Vec2::new(136.8, 283.9), 90.0),
    (Vec2::new(136.2, 291.9), 270.0),
];
/// Units on the ground behind the corner block.
const UNITS: [[f32; 4]; 3] = [
    [134.9, 265.5, 135.8, 266.4],
    [136.6, 265.5, 137.5, 266.4],
    [138.2, 265.5, 139.1, 266.4],
];

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(YARD), 1);
    s.lay(tile, Mat::Concrete, &rect([128.15, 262.0, GRASS[0], 299.0]), 2);
    s.lay(tile, Mat::Lawn, &rect(GRASS), 2);
}

fn draw(s: &mut Scene) {
    fence(s, &FENCE, 1.8, (0.12, 0.012), Mat::Metal);
    fence(s, &GATE, 1.8, (0.12, 0.012), Mat::Metal);
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    for [x0, z0, x1, z1] in UNITS {
        let p = Vec2::new(x0 + x1, z0 + z1) / 2.0;
        s.mat(Mat::Concrete)
            .block(up(p, 0.02), Vec3::X, Vec3::new(1.05, 0.14, 1.05));
        s.mat(Mat::Metal)
            .block(up(p, 0.5), Vec3::X, Vec3::new(0.86, 0.84, 0.86));
        s.mat(Mat::Charcoal)
            .block(up(p, 0.94), Vec3::X, Vec3::new(0.62, 0.05, 0.62));
    }
}
