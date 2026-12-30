//! 502 Poplar Street, the J. H. Napier Building: three storeys of grey-buff brick on the corner of Third Street.
//!
//! Its own axes have `u` to the north along Third Street, up to Poplar Street, and `v` in from Third Street to the
//! west. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/poplar-st-502.md`.

mod front;
mod rest;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0371"],
    address: "502 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the hipped roof, the tall parapet on both streets, the cornice and the belt, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Third Street front: nine bays, arches, paired windows, pilasters, corbels, two fire escapes",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 13 January 2025, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Poplar Street front: the open corner with its column, shop window, great arched window and name stone",
            known: Known::Seen,
            from: "Photo by George Lansing Taylor Jr., 3 September 2011, University of North Florida",
        },
        Evidence {
            what: "The door at the west end of that front, which was boarded up in the photo",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The west and south walls: red brick without windows, stepping down to the back",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 13 January 2025 and 22 January 2026",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(167.0, 370.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, END, WIDE]), 12.8)],

    contents: |s| {
        front::draw(s);
        rest::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
/// How long the building is on Third Street, and on Poplar Street.
const END: f32 = 32.9;
const WIDE: f32 = 10.2;
/// Where the open corner starts, from the south and to the west, and the height of its ceiling.
const PORCH: [f32; 2] = [END - 1.6, 2.25];
const HEAD: f32 = 0.86;
/// The air conditioners behind the building.
const UNITS: [[f32; 2]; 4] = [[-0.9, 1.6], [-0.9, 3.0], [-0.9, 7.0], [-0.9, 9.0]];

const BUFF: Ink = C(0x9c9083);
const PALE: Ink = C(0xa89d8f);
const DARK: Ink = C(0x7d7267);
const CREAM: Ink = C(0xd0c8b2);
const RED: Ink = C(0x9e5038);
const GLASS: Ink = C(0x2e3841);
const IRON: Ink = C(0x5d4c40);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(171.9, 386.6, -90.0));
