//! The park in the median of Poplar Street between 3rd Street and Martin Luther King Jr. Boulevard: the last of the
//! park's fountains, two market pavilions whose roofs tilt opposite ways, and a long lawn with rows of trees.
//! See `docs/research/poplar-street-parks.md`.

use glam::{IVec2, Vec2, Vec3};

use crate::{
    city::{
        Mat, Scene,
        world::{
            outdoors::{rect, round, up},
            parcel::*,
            poplar_parks::{self as parks, Pavilion},
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Poplar Street median, 3rd Street to Martin Luther King Jr. Boulevard",
    evidence: &[
        Evidence {
            what: "Places of the pavilions, fountain basin, channel, bed, gravel, paving, lawns and trees",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Slope and height of both pavilion roofs",
            known: Known::Measured,
            from: "Lidar survey flown December 2019 to February 2020",
        },
        Evidence {
            what: "The fountain's cone of brick in its round basin",
            known: Known::Seen,
            from: "Hood Design Studio's photo of Macon Yards, about 2005, of the fountain like it by 2nd Street",
        },
        Evidence {
            what: "Brick piers, black posts, bollards, upright trees and litter bins",
            known: Known::Seen,
            from: "Google Street View, shown by the owner",
        },
        Evidence {
            what: "Whether the fountain still runs, and whether masonry stands in the bed",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Number of piers, and heights of the fountain, curbs, lamps and trees",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(293.0, 327.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(283.0, 327.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || PAVILIONS.iter().map(Pavilion::top).collect(),

    contents: draw,
    ground: paint,
};

pub const PAVILIONS: [Pavilion; 2] = [
    Pavilion {
        roof: [281.9, 323.1, 288.6, 329.3],
        along_x: false,
        heights: [4.7, 3.35],
        rows: [282.7, 287.7],
        piers: 3,
    },
    Pavilion {
        roof: [290.2, 323.8, 297.1, 330.1],
        along_x: false,
        heights: [3.55, 4.85],
        rows: [291.0, 296.2],
        piers: 3,
    },
];
const CROSSING: f32 = 289.1;

pub const UPRIGHT: [[f32; 2]; 8] = [
    [280.4, 320.5],
    [285.0, 320.5],
    [293.3, 320.5],
    [298.0, 320.5],
    [280.5, 332.3],
    [285.0, 332.3],
    [293.3, 332.3],
    [298.0, 332.3],
];
const BASIN: Vec2 = Vec2::new(227.2, 326.3);
const BED: [f32; 4] = [232.1, 324.3, 239.5, 328.4];
/// The small sign at the west end.
const SIGN: [f32; 4] = [220.8, 324.8, 221.3, 325.8];
const BINS: [[f32; 2]; 2] = [[295.0, 321.0], [284.4, 333.8]];
const MASTS: [[f32; 2]; 8] = [
    [235.8, 318.6],
    [236.0, 334.6],
    [277.1, 317.8],
    [277.3, 335.4],
    [302.0, 317.6],
    [302.1, 335.4],
    [343.0, 318.2],
    [342.8, 334.2],
];

fn draw(s: &mut Scene) {
    for pavilion in &PAVILIONS {
        pavilion.draw(s);
    }
    for p in UPRIGHT {
        parks::column_tree(s, p.into(), 8.0);
    }
    fountain(s);
    let [x0, z0, x1, z1] = BED;
    for curb in [
        [x0, z0, x1, z0 + 0.25],
        [x0, z1 - 0.25, x1, z1],
        [x0, z0 + 0.25, x0 + 0.25, z1 - 0.25],
        [x1 - 0.25, z0 + 0.25, x1, z1 - 0.25],
    ] {
        parks::concrete(s, curb, [0.0, 0.42]);
    }
    parks::slab(s, 0x6E4A33, [x0 + 0.25, z0 + 0.25, x1 - 0.25, z1 - 0.25], [0.0, 0.3]);
    parks::concrete(s, SIGN, [0.0, 1.0]);
    for p in BINS {
        parks::bin(s, p.into());
    }
    for p in parks::bollards(CROSSING) {
        parks::bollard(s, p);
    }
    for p in MASTS {
        parks::mast(s, p.into());
    }
}

/// A cone of brick that water runs down, in a round basin, with a narrow channel to the bed.
fn fountain(s: &mut Scene) {
    let base = map::ground(BASIN);
    for i in 0..16 {
        let turn = |i: usize| Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * 1.4;
        parks::beam(
            s,
            Mat::Stone,
            up(BASIN + turn(i), 0.18),
            up(BASIN + turn(i + 1), 0.18),
            0.32,
        );
    }
    s.mat(Mat::Water).sheet(&round(BASIN, 1.35, 16), base + 0.2, true);
    // Courses of brick, each a little narrower than the one under it.
    for i in 0..7 {
        let outline = round(BASIN, 0.9 - i as f32 * 0.06, 16);
        let (low, high) = (base + i as f32 * 0.17, base + (i + 1) as f32 * 0.17);
        let batch = s.mat(Mat::RedBrick);
        batch.walls(&outline, low, high);
        batch.sheet(&outline, high, true);
    }
    for z in [325.75, 326.85] {
        parks::concrete(s, [228.6, z - 0.12, BED[0], z + 0.12], [0.0, 0.3]);
    }
    s.mat(Mat::Water).block(
        Vec3::new(230.35, base + 0.15, 326.3),
        Vec3::X,
        Vec3::new(3.5, 0.04, 0.86),
    );
}

fn paint(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::Lawn, &rect([221.8, 320.2, 277.8, 332.4]), 6);
    // Crushed slate round the fountain.
    s.paint_in(tile, Mat::Paint, &rect([224.8, 320.8, 241.5, 332.0]), 7);
    s.tinted(0x767A7C, |_| {});
    s.paint_in(tile, Mat::Concrete, &rect([278.1, 318.3, 300.1, 334.0]), 7);
    s.paint_in(tile, Mat::Terracotta, &rect([287.7, 318.3, 290.6, 334.0]), 8);
}
