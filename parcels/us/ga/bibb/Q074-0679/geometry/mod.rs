//! 582, 584 and 586 Poplar Street: three shops under one long front of red brick with a stepped top.
//!
//! Its own axes have `u` to the west along Poplar Street, from Grant's Lounge up to the corner building, and `v` in from
//! the street to the south. Heights are above the lab's floor, 103.0 m above sea level. It is closed: no picture shows
//! its inside. Sources are in `docs/research/poplar-st-582-586.md`.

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
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0679", "Q074-0680", "Q074-0681"],
    address: "582 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the roof and the walls across it, and the heights of the front",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: stepped top, white cornice, windows in threes, shop fronts, sign",
            known: Known::Seen,
            from: "Bibb County tax assessor's photos, 22 January 2026 and 9 June 2025, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The open porch behind, which the assessor's sketches name",
            known: Known::Measured,
            from: "The sketches, and the metal roof in the aerial photo; its posts and rails are guessed",
        },
        Evidence {
            what: "Windows and doors at the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(48.0, 361.0), Vec2::new(42.0, 361.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(54.2, 361.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, ROW.wide, ROW.rear]), 8.2),
            (SITE.plan([0.0, ROW.rear, ROW.wide, PORCH]), 7.0),
        ]
    },

    contents: |s| {
        front::draw(s);
        front::rest(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -3.0;
/// How far back the open porch behind goes, and its posts.
const PORCH: f32 = 18.6;
const POSTS: [f32; 5] = [0.4, 3.7, 7.0, 10.3, 13.6];
/// How far apart the three shops are.
const SHOP: f32 = 6.03;

static ROW: Row = Row {
    wide: 18.1,
    rear: 15.4,
    foot: FOOT,
    stoop: -0.72,
    roof: [7.75, 7.2],
    over: 0.35,
    doorways: &[([2.55, 4.05], [2.7, 3.9], 0.9)],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(57.1, 353.55, 180.0));
