//! 484 Second Street: Ocmulgee Brewpub, in a wide shop of two storeys of tan brick, with its brewing tanks in the window.
//!
//! Its own axes have `u` to the south along Second Street, from its northern neighbour to number 496, and `v` in from the
//! street to the east. Heights are above the lab's floor, 103.0 m above sea level. The pub on the ground floor can be gone
//! into. Sources are in `docs/research/second-st-484.md`.

mod front;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        facade::*,
        house::Site,
        kit::Model,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0417"],
    address: "484 Second St",
    evidence: &[
        Evidence {
            what: "Outline, the slope of the roof, its walls, and what stands on it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: tan brick, white stone, windows, stepped top, marble piers, shop windows, signs",
            known: Known::Seen,
            from: "Photos by the building's architects at clarknexsen.com, and KartaView photos of 30 December 2020, sequence 3396665, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The pub: brewhouse behind a wooden counter, bar, food counter, columns, tin ceiling, lamps, duct, tables, wall paintings",
            known: Known::Seen,
            from: "Photos and text at clarknexsen.com",
        },
        Evidence {
            what: "How far in its parts are, the wall behind the tables in the north, and where the old map hangs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The kitchen, the cellar and the upper floor are left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The words on its signs. What the real ones say about beer is left out, since children play this.

const NAME: &str = "RIVER PEBBLE KITCHEN";

static DETAIL: Detail = Detail {
    at: Vec2::new(52.0, 282.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(FLOORED), FLOOR)],
    doors: || front::doors().into(),

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, WIDE, REAR]), 11.2),
            (SITE.plan([0.0, 0.0, WIDE, 2.4]), TOP),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 14.85;
const REAR: f32 = 27.0;
const TOP: f32 = 12.0;
const FOOT: f32 = -1.5;
const FLOOR: f32 = 0.72;
const CEILING: f32 = 4.45;
/// How far back the pub goes, and its floor, out to the pavement.
const BACK: f32 = 21.9;
const FLOORED: [f32; 4] = [0.3, 0.02, WIDE - 0.3, BACK + 0.05];
/// The doorway between the shop windows: from and to along the street, and how deep.
const WAY: [f32; 2] = [7.75, 9.95];
const DEEP: f32 = 1.5;
/// Where its two doors meet, and how wide each is.
const MEET: f32 = 8.72;
const LEAF: f32 = 0.85;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: FLOOR,
    roof: [9.65, 10.9],
    over: 0.3,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(38.55, 274.85, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in front::doors() {
        m.stops(&door, false);
    }
    front::troughs(&mut m);
    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

/// The same, but only seen.
fn show(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.show(mat, SITE.plan(plan), low, high);
}
