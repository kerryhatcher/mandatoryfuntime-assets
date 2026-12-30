//! The Cherokee Brick and Tile Company, 3250 Waterville Road: a brick plant at work since 1904, with halls of steel round older walls
//! of brick, a barn for clay under a gambrel roof, conveyors between them, and yards full of bricks. The shop and the dynamite shed of its
//! clay mine stand 2 km further, beyond the railway yard: they are in `mine`, which is a parcel of its own as it is out of reach of this one.
//!
//! Every building is a `Shed` in one of `SITES`: `u` goes to the right along a front and `v` goes inward. Heights are above the lab's
//! floor, 103.0 m above sea level. Sources are in `docs/research/cherokee-brick.md`.

mod buildings;
mod machines;
pub mod mine;
mod shed;
mod stacks;

mod yard;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{
    batch::contains,
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::Dice,
        },
        *,
    },
    map,
};
use buildings::{LOW, THIRD, YARD, all};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q094-0001"],
    address: "3250 Waterville Road",
    evidence: &[
        Evidence {
            what: "The place, the size, the walls and the roof of every building, the ground, the stacks of bricks and the poles",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.4 m",
        },
        Evidence {
            what: "The colours of the roofs, and the newest part of the clay store",
            known: Known::Seen,
            from: "The county's aerial photo of 2025",
        },
        Evidence {
            what: "The sides of the plants, the office with its garage, the laboratory, the clay barn, the silos, the conveyors and the dynamite shed",
            known: Known::Seen,
            from: "Photos of 2001 in the National Register nomination",
        },
        Evidence {
            what: "Which machines, kilns, tracks, cars and old walls are inside the two plants",
            known: Known::Seen,
            from: "Photos of 2001 in the nomination",
        },
        Evidence {
            what: "Where in the plants each kiln and machine stands, and the doors on the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(1660.0, 3520.0),
        Vec2::new(1557.0, 3240.0),
        Vec2::new(1537.0, 3303.1),
        Vec2::new(1545.0, 3270.0),
        Vec2::new(1690.0, 3419.0),
        Vec2::new(1576.1, 3453.4),
        Vec2::new(1717.0, 3408.0),
        Vec2::new(1545.5, 3450.0),
        Vec2::new(1664.8, 3591.2),
        Vec2::new(1651.0, 3706.0),
        Vec2::new(1610.0, 3640.0),
        Vec2::new(1683.3, 3640.2),
        Vec2::new(1800.0, 3410.0),
        Vec2::new(1757.0, 3625.0),
        Vec2::new(1793.0, 3546.2),
        Vec2::new(1766.9, 3506.5),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1646.8, 3391.5),
    open_ground: false,

    cellars: || CELLARS.iter().map(|&(k, r, y)| (area(&SITES[k], r), y)).collect(),
    doors: Vec::new,

    tops: || {
        all()
            .map(|shed| (shed.plan(), shed.ridge()))
            .chain(yard::tops())
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        for shed in all() {
            shed.draw(s);
        }
        machines::draw(s);
        yard::draw(s);
    },
    ground: yard::paint,
};

/// Plants 1 and 2, Plant 3, the clay barn, the office, the screens, the grinding hall, the clay store, the shops, the south hall, the
/// loading shed, the brickyard shed, the mine shop, the dynamite shed and the laboratory.
static SITES: LazyLock<[Site; 14]> = LazyLock::new(|| {
    [
        Site::new(1576.1, 3548.4, 26.0),
        Site::new(1535.4, 3392.9, -14.7),
        Site::new(1615.9, 3394.8, 157.4),
        Site::new(1562.1, 3464.6, 248.0),
        Site::new(1710.0, 3371.0, 29.0),
        Site::new(1779.6, 3361.4, 21.0),
        Site::new(1763.4, 3555.7, 29.0),
        Site::new(1680.0, 3437.0, -23.0),
        Site::new(1741.0, 3600.0, 26.0),
        Site::new(1676.4, 3642.5, 28.0),
        Site::new(1648.0, 3714.0, 30.0),
        Site::new(3405.3, 3926.1, -32.0),
        Site::new(3325.5, 4321.0, 24.6),
        Site::new(1605.2, 3660.5, 29.0),
    ]
});
const LABORATORY: usize = 13;

/// The floors: whose, where and how high.
const FLOORS: [(usize, [f32; 4], f32); 15] = [
    (0, [34.5, 5.0, 108.5, 30.0], LOW),
    (0, [-15.5, 30.0, 108.5, 64.0], LOW),
    (0, [-14.5, 64.0, 108.5, 106.0], LOW),
    (0, [33.0, 106.0, 108.5, 135.5], LOW),
    (0, [-14.5, 106.0, 33.0, 119.5], LOW),
    (0, [-7.0, -2.0, 34.5, 30.0], LOW),
    (0, [-15.5, 14.0, -7.0, 30.0], LOW),
    (0, [108.5, 5.0, 146.5, 42.0], LOW),
    (0, [108.5, 42.0, 141.0, 80.5], LOW),
    (0, [34.5, -19.5, 79.5, -0.5], LOW),
    (1, [3.0, 2.0, 48.0, 50.5], THIRD),
    (1, [48.0, 2.0, 97.0, 51.5], THIRD),
    (1, [97.0, 7.0, 118.0, 45.0], THIRD),
    (1, [51.0, 51.5, 96.5, 137.0], THIRD),
    (3, [-43.0, 14.0, -11.5, 20.5], YARD),
];
/// Those that lie lower than the ground beside them.
const CELLARS: [(usize, [f32; 4], f32); 4] = [
    (0, [-7.0, -2.0, 34.5, 30.0], LOW),
    (0, [-15.5, 14.0, -7.0, 30.0], LOW),
    (1, [3.0, 2.0, 48.0, 50.5], THIRD),
    (3, [-43.0, 14.0, -11.5, 20.5], YARD),
];

/// The sills of the wide doors, with the height of the floor inside: the yard comes up to them in a slope, for the trucks.
static SILLS: LazyLock<Vec<(Vec2, Vec2, f32)>> =
    LazyLock::new(|| all().filter(|shed| shed.open).flat_map(|shed| shed.sills()).collect());

/// The height of a point of the ground grid, which is `natural` away from here: it is kept under the floors.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if (3390.0..3440.0).contains(&p.x) && (3880.0..3940.0).contains(&p.y) {
        return mine::level(p, natural);
    }
    if !(1500.0..1740.0).contains(&p.x) || !(3180.0..3640.0).contains(&p.y) {
        return natural;
    }
    let natural = SILLS.iter().fold(natural, |y, &(a, b, floor)| {
        let along = b - a;
        let off = p.distance(a + along * ((p - a).dot(along) / along.length_squared()).clamp(0.0, 1.0));
        y.max(floor - 0.1 - (off - 1.8).max(0.0) * 0.16)
    });
    let under = FLOORS
        .iter()
        .filter(|(k, [u0, v0, u1, v1], _)| contains(&area(&SITES[*k], [u0 + 0.2, v0 + 0.2, u1 - 0.2, v1 - 0.2]), p))
        .fold(natural, |y, f| y.min(f.2 - 0.12));
    // The yard before the garage.
    if contains(&area(&SITES[3], [-46.0, 6.0, -11.5, 16.5]), p) {
        under.min(YARD - 0.04)
    } else {
        under
    }
}

const BRICK: Ink = C(0x8f4a3a);
/// The walls from before the steel.
const OLD: Ink = C(0x9a5f4a);
const SHEET: Ink = C(0x8b8a84);
const UNDER: Ink = C(0x6f706d);
const STEEL: Ink = C(0x55585a);
const TRIM: Ink = C(0xc9c6bb);
const CEMENT: Ink = C(0xa9a59b);
const RUSTY: Ink = C(0x7d5442);
const PIPE: Ink = C(0xb4b1a6);

fn area(site: &Site, r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(site.plan(r))
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (k, r, y) in FLOORS {
        m.floor(area(&SITES[k], r), y, 1.6, Mat::Concrete, Mat::Concrete);
    }
    machines::build(&mut m);
    yard::build(&mut m);
    m
});
