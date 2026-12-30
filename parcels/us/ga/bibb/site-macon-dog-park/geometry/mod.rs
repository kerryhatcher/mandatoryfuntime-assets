//! Macon Dog Park, on Adams Street at Chestnut: fenced lawns for large and small dogs, with a creek through them.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The creek bed is in the surveyed ground. Sources are in `docs/research/macon-dog-park.md`.

mod bridges;
mod culverts;
mod grounds;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::{
    batch::contains,
    city::{
        world::{
            kit::Model,
            outdoors::{self, bench, boulder, from_line, rect, round, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Macon Dog Park, 831 Adams Street",
    evidence: &[
        Evidence {
            what: "Lines of the fences, creek, bridges, shelter, tree ring, worn paths and car park",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Heights of the ground and creek bed, and the place and size of each large tree",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Colours of the bridges and the shelter, the black fences, benches and agility obstacles",
            known: Known::Seen,
            from: "Photos on visitmacon.org and barkparkfinder.com",
        },
        Evidence {
            what: "Where the creek comes out from under the road and where it goes into the railroad's bank",
            known: Known::Measured,
            from: "County elevation (USGS lidar), and the county's aerial photo of 2025",
        },
        Evidence {
            what: "The concrete culvert: beam, pier, side wall, square opening and pipe rail",
            known: Known::Seen,
            from: "The owner, with a street view of September 2019",
        },
        Evidence {
            what: "That the other culvert is of brick and over 2 m tall",
            known: Known::Seen,
            from: "The owner",
        },
        Evidence {
            what: "Its arch, its wall and its width, and the sizes of the concrete one to about 0.3 m",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A small lending library in the shape of a blue police box",
            known: Known::Seen,
            from: "Mercer Cluster, April 2014",
        },
        Evidence {
            what: "Where the lending library stands, and whether it is still there",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the fences, bridges and shelter, and how the gates hang",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Words on the signs, and the exact shapes of the agility obstacles",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1310.0, 1050.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        bridges::draw(s);
        culverts::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    bridges::build(&mut m);
    m
});

/// The edge of the park, which is the line of its outer fence, and the car park.
const EDGE: &[[f32; 2]] = &[
    [-1300.0, 1085.0],
    [-1300.0, 1101.0],
    [-1351.0, 1101.0],
    [-1351.0, 1085.2],
    [-1357.0, 1083.0],
    [-1357.0, 968.0],
    [-1330.0, 963.0],
    [-1300.0, 964.0],
    [-1279.0, 968.0],
    [-1271.0, 972.0],
    [-1266.0, 988.0],
    [-1262.0, 1006.0],
    [-1248.0, 1005.0],
    [-1235.0, 1014.0],
    [-1273.0, 1022.0],
    [-1273.0, 1093.7],
    [-1299.8, 1093.7],
];
