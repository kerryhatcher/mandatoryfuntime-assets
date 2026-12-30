//! 497 Second Street: Andalusia, a Spanish restaurant under an upper floor of painted brick, on the corner of Poplar Street.
//!
//! Its own axes have `u` to the north along Second Street, from the corner to number 487, and `v` in from the street to the
//! west. Heights are above the lab's floor, 103.0 m above sea level. The dining room and its bar can be gone into. Sources
//! are in `docs/research/second-st-497.md`.

mod front;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0407"],
    address: "497 Second St",
    evidence: &[
        Evidence {
            what: "Outline, ridged roof, its height, and the ramp on the pavement",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Both fronts: shop windows, arched windows, cornice, ramp with its railing",
            known: Known::Seen,
            from: "Photos of the restaurant that was here until 2025, at hey-restaurants.com and mymcr.net, and KartaView photos of 30 December 2020, sequence 3396665, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Colours, striped awnings and neon sign of 2026",
            known: Known::Seen,
            from: "Photos at andalusiamacon.com, 2026",
        },
        Evidence {
            what: "Dining room: benches, tables, curtains, lamps, duct, bar with its tiles and shelves, plates on the wall",
            known: Known::Seen,
            from: "Photos at andalusiamacon.com, 2026",
        },
        Evidence {
            what: "The size of the dining room, and where the bar and the benches stand in it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The kitchen, the cellar and the upper floor are left out: no photo was found. The windows far along Poplar Street and at the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-12.0, 294.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(FLOORED), FLOOR)],
    doors: || front::doors().into(),

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 11.7)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 10.9;
/// It ends at the wall of 617 Poplar Street.
const REAR: f32 = 23.85;
const TOP: f32 = 11.55;
const FOOT: f32 = 0.2;
const FLOOR: f32 = 1.48;

/// How far back the dining room goes, and its floor.
const BACK: f32 = 13.6;
const FLOORED: [f32; 4] = [0.3, 0.0, NORTH + 0.1, BACK + 0.05];
/// The wall at its northern side, before the stair to the upper floor.
const NORTH: f32 = 9.25;
/// The two doors: from and to along the street.
const WAY: [f32; 2] = [4.35, 6.09];
const LEAF: f32 = 0.86;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(4.4, 299.6, -90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in front::doors() {
        m.stops(&door, false);
    }
    front::ramp(&mut m);
    m
});
