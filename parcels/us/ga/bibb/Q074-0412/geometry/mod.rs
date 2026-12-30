//! Hotel Forty Five, 401 Cotton Avenue: a wedge of 1923 and the tower of 1941 behind it, which were the Bankers Insurance Building
//! and have been a hotel since 2022. One can walk through the coffee shop and the lobby, up the stair to a floor of guest rooms, and on
//! to the bar and its terrace on the wedge's roof.
//!
//! `u` runs along Cherry Street from the tower's east end to its west end, and `v` from there to the point of the wedge. Sources are
//! in `notes/hotel-forty-five.md` in the research cache.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, vec2, vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::{
    batch::contains,
    city::{
        world::{graves::level_wall, house::Site, kit::Model, outdoors, parcel::*},
        *,
    },
    map,
};

mod grounds;
mod inside;
mod outside;

const PLANS: &str = "Plans of the eleven floors of 2013 and 2014 in the county's request for proposals 16-058-CW";
const LIDAR: &str = "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025";
const PHOTOS: &str = "Photos of the Georgia Trust, the builder, the designers and the hotel, looked at only";

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0412"],
    address: "401 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Outlines of the lower floors, the wedge and the tower, their windows, the stair, the lifts and the lift lobbies",
            known: Known::Measured,
            from: PLANS,
        },
        Evidence {
            what: "Heights of the roofs, the crown, the machines on the roof, the terraces, low walls and beds round it",
            known: Known::Measured,
            from: LIDAR,
        },
        Evidence {
            what: "Tan brick, pale panels, stone foot, bands, names, canopy, terrace with its rail, turf and furniture",
            known: Known::Seen,
            from: PHOTOS,
        },
        Evidence {
            what: "Looks of the lobby, the coffee shop, the restaurant and bar, the guest rooms and the bar on the sixth floor",
            known: Known::Seen,
            from: PHOTOS,
        },
        Evidence {
            what: "The levels of the first five floors, fitted between the street and the two roofs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which room is where, as the plans are from before the hotel; the ballroom, which no photo shows; the inner walls of the guest rooms",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The ramp in the lobby is left out, and floors 3, 4 and 7 to 11 stay shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-133.0, 185.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(inside::STREET), FLOORS[0])],
    doors: inside::doors,

    tops: || {
        vec![
            (SITE.outline(&LOW), FLOORS[3] + 0.6),
            (SITE.outline(&WEDGE), FLOORS[5] + 1.0),
            (SITE.outline(&TOWER), ROOF + 0.5),
            (SITE.plan(outside::CROWN), outside::CROWN_TOP),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// The first six floors. The lower floors in front of the tower end at the fourth, and the wedge at the sixth.
const FLOORS: [f32; 6] = [2.0, 5.2, 8.9, 12.5, 15.7, 19.0];
/// How high each floor above those is, and the tower's roof.
const STOREY: f32 = 3.15;
const ROOF: f32 = 37.9;
/// The landing inside the door on Cotton Avenue.
const LANDING: f32 = 3.85;

type Outline<const N: usize> = [[f32; 2]; N];
const LOW: Outline<8> = [
    [0.0, 1.9],
    [2.8, 1.9],
    [2.8, 0.54],
    [25.66, 0.54],
    [25.66, 24.5],
    [3.4, 24.5],
    [0.9, 20.6],
    [0.0, 18.5],
];
const WEDGE: Outline<5> = [[7.5, 24.5], [4.4, 26.5], [11.0, 36.1], [25.6, 36.1], [25.6, 24.5]];
const TOWER: Outline<20> = [
    [8.15, 0.75],
    [20.75, 0.75],
    [20.75, 2.6],
    [24.35, 2.6],
    [24.35, 7.75],
    [25.66, 7.75],
    [25.66, 17.9],
    [24.35, 17.9],
    [24.35, 22.6],
    [20.7, 22.6],
    [20.7, 24.5],
    [8.15, 24.5],
    [8.15, 22.6],
    [4.3, 22.6],
    [4.3, 17.9],
    [2.95, 17.9],
    [2.95, 7.75],
    [4.3, 7.75],
    [4.3, 2.6],
    [8.15, 2.6],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-119.15, 168.25, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});

/// The same, but only seen.
fn show(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.show(mat, SITE.plan(plan), low, high);
}
