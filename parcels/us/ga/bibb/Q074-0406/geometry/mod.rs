//! 623 Poplar Street: the furniture store's car park between two alleys, behind low walls.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. Sources are in
//! `docs/research/poplar-st-623.md`.

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{
        outdoors::{rect, shrub, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "623 Poplar St",
    numbers: &["Q074-0406"],
    evidence: &[
        Evidence {
            what: "Lines of the lot, its walls, stalls and pale patches, and the heights of the walls",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, with heights from lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "Make of the walls, the wooden fence with its door and white board, and the sign",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 10 July 2026",
        },
        Evidence {
            what: "Where cars and the skip stand",
            known: Known::Seen,
            from: "The aerial photo. They are what stood there on one day; a lorry in the north-east corner is left out",
        },
        Evidence {
            what: "Where the post of the sign stands, to about a metre",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-45.0, 286.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground,
};

const LOT: [f32; 4] = [-59.25, 273.9, -29.3, 299.1];
const WHITE: Ink = C(0xa9a69d);
const BRICK: Ink = C(0x8a5a47);
const BLOCKS: Ink = C(0x8f8a78);
const WINE: Ink = C(0x5a2a2a);
/// The walls: on the alley, on the street, and towards the yard behind. Each with its top and its paint.
const WALLS: [([Vec2; 2], f32, Ink); 3] = [
    ([Vec2::new(-59.4, 269.0), Vec2::new(-59.4, 298.85)], 4.1, BLOCKS),
    ([Vec2::new(-59.55, 299.0), Vec2::new(-34.4, 299.0)], 4.1, WHITE),
    ([Vec2::new(-57.0, 273.9), Vec2::new(-37.3, 273.9)], 3.3, BRICK),
];
/// The wooden fence across the corner.
const FENCE: [Vec2; 2] = [Vec2::new(-59.1, 275.0), Vec2::new(-54.8, 271.3)];
const CARS: [(Vec2, f32); 10] = [
    (Vec2::new(-55.3, 275.65), 270.0),
    (Vec2::new(-55.7, 281.0), 90.0),
    (Vec2::new(-55.6, 289.2), 90.0),
    (Vec2::new(-43.5, 280.8), 90.0),
    (Vec2::new(-38.0, 283.7), 90.0),
    (Vec2::new(-42.8, 291.7), 270.0),
    (Vec2::new(-38.2, 294.7), 90.0),
    (Vec2::new(-43.3, 297.4), 90.0),
    (Vec2::new(-37.3, 297.4), 90.0),
    (Vec2::new(-33.3, 278.8), 180.0),
];
const SKIP: (Vec2, f32) = (Vec2::new(-57.0, 297.1), 30.0);
const SIGN: Vec2 = Vec2::new(-33.95, 298.7);
/// The bushes on the pavement before the wall.
const BUSHES: [f32; 7] = [-52.2, -50.0, -47.9, -45.7, -43.5, -41.3, -39.2];

fn bush(x: f32) -> Vec2 {
    Vec2::new(x, 299.85)
}

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(LOT), 1);
    for patch in [
        [[-56.8, 293.9], [-53.8, 292.1], [-51.7, 295.6], [-54.8, 297.1]],
        [[-49.4, 291.05], [-46.3, 290.4], [-45.7, 293.1], [-48.5, 294.0]],
    ] {
        s.lay(tile, Mat::Concrete, &patch, 2);
    }
    let mut line = |x0: f32, z0: f32, x1: f32, z1: f32| s.lay(tile, Mat::Trim, &rect([x0, z0, x1, z1]), 3);
    for z in [276.8, 279.7, 282.4, 285.1, 287.85, 290.55, 293.3] {
        line(-58.5, z - 0.05, -53.6, z + 0.05);
    }
    for (z, from) in [
        (282.4, -44.5),
        (285.0, -45.0),
        (288.0, -45.0),
        (290.7, -41.5),
        (293.3, -44.7),
        (296.1, -44.7),
    ] {
        line(from, z - 0.05, -40.55, z + 0.05);
        line(-40.45, z - 0.05, -35.5, z + 0.05);
    }
    line(-40.55, 280.0, -40.45, 296.6);
}

fn draw(s: &mut Scene) {
    for (n, ([a, b], top, paint)) in WALLS.into_iter().enumerate() {
        let (x, z) = ([a.x.min(b.x), a.x.max(b.x)], [a.y.min(b.y), a.y.max(b.y)]);
        let half = if x[1] - x[0] > z[1] - z[0] {
            [0.0, 0.14]
        } else {
            [0.14, 0.0]
        };
        cube(
            s,
            paint,
            [x[0] - half[0], x[1] + half[0]],
            [0.6, top],
            [z[0] - half[1], z[1] + half[1]],
        );
        cube(
            s,
            if n == 1 { C(0xb8b5ac) } else { C(0x9c978a) },
            [x[0] - half[0] * 1.25, x[1] + half[0] * 1.25],
            [top, top + 0.06],
            [z[0] - half[1] * 1.25, z[1] + half[1] * 1.25],
        );
    }
    // Old brick shows under the blocks of the wall on the alley, on the side of the cars.
    cube(s, BRICK, [-59.26, -59.23], [0.6, 2.7], [275.2, 298.8]);
    boards(s);
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    let along = Vec3::new(SKIP.1.to_radians().cos(), 0.0, -SKIP.1.to_radians().sin());
    block(s, C(0x24332c), up(SKIP.0, 0.68), along, Vec3::new(1.65, 1.2, 1.7));
    block(s, IRON, up(SKIP.0, 1.32), along, Vec3::new(1.7, 0.08, 1.76));
    for x in BUSHES {
        shrub(s, bush(x), 0.8, Mat::FreshLeaf);
    }
    sign(s);
}

const IRON: Ink = C(0x17181a);

/// A fence of boards, painted dark red, with a door and a white board on it.
fn boards(s: &mut Scene) {
    let [a, b] = FENCE;
    let along = (b - a).normalize();
    let way = Vec3::new(along.x, 0.0, along.y);
    let long = a.distance(b);
    // It faces the cars.
    let f = Face::new(Vec3::new(a.x, 0.0, a.y), way.cross(Vec3::Y));
    let foot = up(a.midpoint(b), 0.0).y;
    slab(s, WINE, f, [0.0, long], [foot - 0.4, foot + 2.3], [-0.04, 0.04]);
    for i in 0..12 {
        let y = foot + 0.1 + 0.18 * i as f32;
        slab(s, C(0x4a2222), f, [0.0, long], [y, y + 0.02], [0.04, 0.045]);
    }
    slab(s, C(0x3d1d1e), f, [3.4, 4.4], [foot + 0.05, foot + 2.1], [0.045, 0.07]);
    slab(s, C(0xbab8b0), f, [0.5, 2.3], [foot + 1.0, foot + 2.2], [0.045, 0.08]);
}

/// The black board on a wooden post at the way in.
fn sign(s: &mut Scene) {
    let foot = up(SIGN, 0.0).y;
    let f = Face::new(Vec3::new(SIGN.x, foot, SIGN.y), Vec3::Z);
    slab(s, C(0x6f6558), f, [-0.07, 0.07], [-0.3, 3.35], [-0.07, 0.07]);
    slab(s, IRON, f, [-0.48, 0.48], [1.85, 3.1], [0.07, 0.1]);
    for (text, y, pixel) in [
        ("PRIVATE PARKING", 2.98, 0.0095),
        ("24-7", 2.84, 0.0095),
        ("BERT MAXWELL", 2.7, 0.0095),
        ("CUSTOMER PARKING", 2.56, 0.0092),
        ("ALL OTHERS TOWED", 2.08, 0.0092),
        ("AT OWNERS EXPENSE", 1.94, 0.0075),
    ] {
        s.letters(Mat::Trim, text, f.p(0.0, y, 0.106), f.right, f.out, pixel);
    }
}
