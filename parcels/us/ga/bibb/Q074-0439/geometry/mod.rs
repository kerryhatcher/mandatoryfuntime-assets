//! 674 Poplar Street: a large car park that runs through from Poplar Street to the lane behind.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. Sources are in
//! `docs/research/poplar-st-674.md`.

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{Ink::C, *};
use crate::city::{
    world::{
        outdoors::{rect, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "674 Poplar St",
    numbers: &["Q074-0439"],
    evidence: &[
        Evidence {
            what: "Lines of the lot, its grass, the three rows of stalls, and the places of the poles and barrels",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The barrels are orange with white bands; no kerb between the grass and the paving",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo of 678 Poplar Street, 17 May 2023, which shows the front of the lot",
        },
        Evidence {
            what: "Which stalls have a car",
            known: Known::Seen,
            from: "The aerial photo. They are what stood there on one day",
        },
        Evidence {
            what: "Height of the poles, and the wire between two of them",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-81.0, 385.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground,
};

const LOT: [f32; 4] = [-101.6, 353.6, -60.3, 416.8];
/// Two strips along the pavement, with the way in between them.
const GRASS: [[f32; 4]; 2] = [[-101.2, 353.8, -79.6, 356.0], [-68.5, 353.8, -64.6, 356.0]];
/// The first line of the stalls, and the space between lines.
const FIRST: f32 = 359.7;
const STEP: f32 = 2.76;
/// Each row of stalls: from and to across, and the number of its last line.
const ROWS: [([f32; 2], usize); 4] = [
    ([-100.6, -95.2], 17),
    ([-87.7, -82.25], 18),
    ([-82.15, -76.6], 18),
    ([-69.4, -64.0], 20),
];
const CARS: [(Vec2, f32); 8] = [
    (Vec2::new(-97.6, 357.5), 90.0),
    (Vec2::new(-85.3, 363.85), 270.0),
    (Vec2::new(-79.9, 363.85), 90.0),
    (Vec2::new(-66.65, 358.2), 270.0),
    (Vec2::new(-66.65, 363.85), 270.0),
    (Vec2::new(-66.65, 374.9), 90.0),
    (Vec2::new(-66.65, 394.2), 270.0),
    (Vec2::new(-66.8, 402.5), 90.0),
];
/// The first two stand at the edge of the lane, at x -64.2 and -64.0 in the photo. They are up to 0.55 m further in, clear of the vans.
const POLES: [Vec2; 4] = [
    Vec2::new(-64.55, 370.0),
    Vec2::new(-64.55, 384.0),
    Vec2::new(-101.2, 382.3),
    Vec2::new(-101.1, 416.5),
];
const TALL: f32 = 9.0;
const BARRELS: [Vec2; 4] = [
    Vec2::new(-78.2, 354.2),
    Vec2::new(-76.3, 354.0),
    Vec2::new(-74.0, 353.9),
    Vec2::new(-71.6, 353.9),
];

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(LOT), 1);
    for strip in GRASS {
        s.lay(tile, Mat::Lawn, &rect(strip), 2);
    }
    for ([a, b], last) in ROWS {
        for i in 0..=last {
            let z = FIRST + STEP * i as f32;
            s.lay(tile, Mat::Trim, &rect([a, z - 0.05, b, z + 0.05]), 2);
        }
    }
    s.lay(
        tile,
        Mat::Trim,
        &rect([-82.25, FIRST - 0.05, -82.15, FIRST + STEP * 18.0 + 0.05]),
        2,
    );
}

fn draw(s: &mut Scene) {
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    let wood = C(0x5d5044);
    for (i, p) in POLES.into_iter().enumerate() {
        let foot = up(p, 0.0).y;
        drum(s, wood, p.into(), (foot - 0.3, 0.16), (foot + TALL, 0.11), 8, 0.0);
        // Only the two on the east side carry a crossbar.
        if i < 2 {
            block(s, wood, up(p, TALL - 0.6), Vec3::X, Vec3::new(2.0, 0.11, 0.09));
        }
    }
    for side in [-0.85, 0.85] {
        let [a, b] = [POLES[0], POLES[1]].map(|p| up(p + Vec2::X * side, TALL - 0.5));
        let along = (b - a).normalize();
        s.mat(Mat::Charcoal).tilted_block(
            (a + b) / 2.0,
            along,
            Vec3::X.cross(along).normalize(),
            Vec3::new(a.distance(b), 0.025, 0.025),
        );
    }
    for p in BARRELS {
        let foot = up(p, 0.0).y;
        for (low, high, r, paint) in [
            (0.0, 0.09, 0.3, C(0x1d1d1f)),
            (0.09, 0.35, 0.25, C(0xb8501f)),
            (0.35, 0.5, 0.24, C(0xc9c8c2)),
            (0.5, 0.66, 0.23, C(0xb8501f)),
            (0.66, 0.81, 0.22, C(0xc9c8c2)),
            (0.81, 1.02, 0.21, C(0xb8501f)),
        ] {
            drum(s, paint, p.into(), (foot + low, r), (foot + high, r), 12, 0.0);
        }
    }
}
