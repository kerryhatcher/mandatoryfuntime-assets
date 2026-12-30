//! 616 Poplar Street: Shuster's, an ice cream and candy shop, in the western half of a grey front with eight round-headed
//! windows.
//!
//! Its own axes have `u` to the west along Poplar Street, from number 614 to 620, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. The shop can be gone into. Sources are in
//! `docs/research/poplar-st-614-616.md`.

mod front;
mod shop;

use std::sync::LazyLock;

use glam::Vec2;

use super::poplar_st_614::{BLACK, GLASS, GREY, upper};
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
    numbers: &["Q074-0437"],
    address: "616 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, the slope of the roof, the cornice, and what stands on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: paint, windows, cornice, black shop front, its two doors, sign, cone and benches",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 22 January 2026, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The shop: candy wall, round sign, flavours, counter, menus, pink chairs, party room, duct and beams",
            known: Known::Seen,
            from: "Photos in den.mercer.edu, maconmelody.com and 41nbc.com, 2025",
        },
        Evidence {
            what: "The size of the shop, how far in its parts are, and the stair behind the other door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The wall at the back and its windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The flats upstairs are left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-28.0, 367.0),
    open_ground: false,

    cellars: || vec![(SITE.plan(FLOORED), FLOOR)],
    doors: || vec![front::door()],

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 12.3)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 9.3;
const REAR: f32 = 29.0;
const FOOT: f32 = 0.6;
const FLOOR: f32 = 2.32;
/// How far back the shop goes, and its floor, out to the pavement.
const BACK: f32 = 13.4;
const FLOORED: [f32; 4] = [1.45, 0.02, 9.05, BACK + 0.05];
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: FLOOR,
    roof: [12.38, 11.15],
    over: 0.1,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-23.5, 352.9, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), false);
    m
});
