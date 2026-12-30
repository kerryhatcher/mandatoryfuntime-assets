//! 485 Third Street: four shops of two storeys at the corner of Poplar Street, with tiled walls between their roofs.
//!
//! Its own axes have `u` to the north along Third Street, from the corner, and `v` in from there to the west. Heights are above
//! the lab's floor, 103.0 m above sea level. No photo of it was found, so its fronts follow what the lidar shows, and the rest
//! of them is a guess. It is closed. Sources are in `docs/research/third-st-485.md`.

mod front;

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
    numbers: &["R073-0344"],
    address: "485 Third St",
    evidence: &[
        Evidence {
            what: "Outline, the slopes of the four roofs, the tiled walls between them, the light well, machines, and the tops of the walls",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "How high the ledges over the shops and the upper windows on the two streets are, and the canopy on Poplar Street",
            known: Known::Measured,
            from: "The few lidar points on those walls, to about 0.3 m",
        },
        Evidence {
            what: "Red brick at the top of the northernmost shop, pale tops on the others",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "All else on the fronts and at the back: paint, how many windows, shop windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(155.0, 269.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(155.0, 287.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 8.5)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 34.4;
const REAR: f32 = 30.7;
const FOOT: f32 = -3.6;
/// The top of the walls on the two streets.
const TOP: f32 = 8.52;
/// The walls between the shops, along Third Street.
const PARTS: [f32; 3] = [9.6, 17.45, 26.1];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(170.1, 299.75, -90.0));
