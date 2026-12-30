//! 476 Third Street, the Dannenberg Lofts: a department store of three storeys, with a part of four behind, now flats.
//!
//! Its own axes have `u` to the south along Third Street from the neighbour's wall, and `v` in from there to the east.
//! Heights are above the lab's floor, 103.0 m above sea level. One can walk in from Third Street to the long hall under
//! the skylight, down to its lowest floor, up to its galleries, and into three flats. Sources are in
//! `docs/research/third-st-476.md`.

mod entry;
mod flats;
mod front;
mod rear;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0336"],
    address: "476 Third St",
    evidence: &[
        Evidence {
            what: "Outline, the three strips of the roof, the skylight, the taller part behind, and what stands on the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Third Street front: windows, white stone, cornice, shop fronts, fire escape",
            known: Known::Seen,
            from: "Photo in the listing at RentCafe, with sizes scaled from the measured corners",
        },
        Evidence {
            what: "Poplar Street side: windows, the painted name, the narrow arched windows behind",
            known: Known::Seen,
            from: "The same photo, and the picture made by the building's designers",
        },
        Evidence {
            what: "Entrance with its glass cases, the hall with its columns, beams, galleries and skylight, and three flats",
            known: Known::Seen,
            from: "Photos in the listing at RentCafe",
        },
        Evidence {
            what: "Sizes inside, judged from the photos, the windows and the roof; the hall lies under the skylight",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Where the stair is, and where each of the three flats is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "North, east and back walls, and the lower windows of the part behind",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(245.0, 285.0),
    open_ground: false,

    cellars: || {
        vec![
            (SITE.plan([WEST_IN[0], 0.32, SOUTH_IN, LOWER]), FLOORS[1]),
            (SITE.plan([HALL[0], LOWER, HALL[1], END]), FLOORS[0]),
            (
                SITE.plan([HALL[1], WELL[0] - 0.06, WELL[2] + 0.06, WELL[1] + 0.06]),
                FLOORS[0],
            ),
            (SITE.plan([0.35, flats::NORTH[0], HALL[0], flats::NORTH[1]]), FLOORS[1]),
            (SITE.plan([HALL[0], END, SOUTH_IN, flats::REAR[1]]), FLOORS[1]),
        ]
    },
    doors: || entry::doors().into_iter().chain(flats::doors()).collect(),

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, SOUTH, MIDDLE]), 13.0),
            (SITE.plan([0.0, MIDDLE, SOUTH, EAST]), 16.8),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        rear::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -5.8;
/// The lowest floor of the hall, the one at Third Street, and the two over it.
const FLOORS: [f32; 4] = [-7.0, -3.42, 1.95, 6.95];
const SOUTH: f32 = 32.3;
/// Where the front part ends, and the whole.
const MIDDLE: f32 = 46.4;
const EAST: f32 = 65.6;
/// The inner faces of the outer walls on the south, and of the entrance on both sides.
const SOUTH_IN: f32 = 31.88;
const WEST_IN: [f32; 2] = [11.6, 19.2];
/// The hall: its long walls, where its lowest floor starts, and where it ends.
const HALL: [f32; 2] = [10.5, 19.3];
const LOWER: f32 = 14.0;
const END: f32 = 46.3;
/// The stair, off the south side of the hall: from and to along the hall, and how far in it goes.
const WELL: [f32; 3] = [29.5, 32.6, 27.7];
/// The underside of the roof.
const ROOF: f32 = 11.2;

const BRICK: Ink = C(0xa04a34);
const OLD_BRICK: Ink = C(0x964634);
const DARK_BRICK: Ink = C(0x7a3526);
const WHITE: Ink = C(0xcfccc2);
const PAINT: Ink = C(0xb3b0a3);
const GLASS: Ink = C(0x33404a);
const BLIND: Ink = C(0x777560);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(222.2, 268.0, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let m = Model::default();

    m
});

/// A direction on the map from one in the building's own axes.
fn turn(d: Vec2) -> Vec2 {
    SITE.0.u * d.x + SITE.0.v * d.y
}
