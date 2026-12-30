//! The Georgia Industrial Home, 4690 North Mumford Road: a home for children on a hill at the edge of the county since 1899. Mumford
//! Memorial Hall of about 1906 stands behind six white columns, with five brick cottages of 1937 to 1963 beside it.
//!
//! Each building is a `House` with its own `Site`: `u` goes to the right along its front and `v` goes inward. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/georgia-industrial-home.md`.

mod cottages;
mod grounds;
mod hall;
mod house;
mod rooms;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    joseph_league_house::{Cover, shingles},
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
            runs::{self, Dice, Fill, Hole, Leaf, Run, Side},
        },
        *,
    },
    map,
};
use house::{End, House, Kind, Row};

pub static PARCEL: Parcel = Parcel {
    numbers: &["L072-0006"],
    address: "4690 North Mumford Road",
    evidence: &[
        Evidence {
            what: "Roofs, walls and the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The sides of the buildings, with their windows, doors and porches",
            known: Known::Seen,
            from: "Photos of 2015 in the National Register nomination",
        },
        Evidence {
            what: "Which rooms there are, in which order, and the doors between them",
            known: Known::Seen,
            from: "Sketch plans in the nomination, which are not to scale",
        },
        Evidence {
            what: "The halls, the front office, the meeting room and the dining room of Mumford Hall, the living room of Geico Cottage and the foyer of McCommon Cottage",
            known: Known::Seen,
            from: "Photos of 2015 in the nomination",
        },
        Evidence {
            what: "How large each room is, the rooms in the cellars, and most of the furniture",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-7120.0, 3858.0),
        Vec2::new(-7106.0, 3890.0),
        Vec2::new(-7053.0, 3924.0),
        Vec2::new(-7012.0, 3957.0),
        Vec2::new(-6884.0, 3948.0),
        Vec2::new(-7059.0, 3981.5),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-7076.0, 3911.0),
    open_ground: false,

    cellars,
    doors: || HOUSES.iter().flat_map(House::doors).collect(),

    tops: || {
        HOUSES
            .iter()
            .flat_map(|h| h.tops.iter().map(|&(r, y)| (area(&h.site, r), y)))
            .chain(grounds::tops())
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        for house in HOUSES.iter() {
            house.draw(s);
        }

        hall::draw(s);
        cottages::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// Mumford Hall, then the cottages: Lions, Geico, Baldwin, Anderson and McCommon.
static HOUSES: LazyLock<[House; 6]> = LazyLock::new(|| {
    [
        hall::house(),
        cottages::lions(),
        cottages::geico(),
        cottages::baldwin(),
        cottages::anderson(),
        cottages::mccommon(),
    ]
});

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = hall::CELLARS
        .iter()
        .map(|&(r, y)| (area(&HOUSES[0].site, r), y))
        .collect();
    all.push((area(&HOUSES[2].site, cottages::CELLAR), cottages::UNDER));
    all
}

const BRICK: Ink = M(Mat::RedBrick);
const BROWN: Ink = C(0x8a4a38);
const STONE: Ink = C(0xb8a888);
const WHITE: Ink = C(0xe8e6de);
const CREAM: Ink = C(0xe6dfc6);
const WOOD: Ink = C(0x5a3a26);
const DECK: Ink = C(0x7d6c58);
const BLACK: Ink = C(0x1b1c1e);
const GREY: Ink = C(0x9c9a92);
const COVER: Cover = Cover {
    inks: [C(0x5d564f), C(0x655d55), C(0x565049), C(0x6b635a)],
    line: C(0x3a3631),
    soffit: WHITE,
    fascia: WHITE,
};

fn area(site: &Site, r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(site.plan(r))
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, site: &Site, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    site.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

/// A rail on thin posts between two places `[u, y, v]`, whose `y` is that of the feet.
fn rail(s: &mut Scene, site: &Site, ink: Ink, [a, b]: [[f32; 3]; 2], high: f32, every: f32) {
    let (p, q) = (site.p3(a[0], a[1], a[2]), site.p3(b[0], b[1], b[2]));
    beam(s, ink, p + Vec3::Y * high, q + Vec3::Y * high, [0.06, 0.05]);
    beam(s, ink, p + Vec3::Y * 0.1, q + Vec3::Y * 0.1, [0.04, 0.04]);
    let count = (p.distance(q) / every).ceil().max(1.0) as usize;
    let half = if every > 0.5 { 0.045 } else { 0.012 };
    for i in 0..=count {
        let at = p.lerp(q, i as f32 / count as f32);
        cube(
            s,
            ink,
            [at.x - half, at.x + half],
            [at.y, at.y + high - 0.02],
            [at.z - half, at.z + half],
        );
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for house in HOUSES.iter() {
        house.build(&mut m);
    }

    hall::build(&mut m);
    cottages::build(&mut m);
    grounds::build(&mut m);
    m
});
