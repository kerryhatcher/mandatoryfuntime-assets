//! 446 Poplar Street: a brick shop of three storeys and a row of three of two storeys, built in 1890, now offices.
//!
//! Its own axes have `u` to the west along Poplar Street from the wall it shares with number 400, and `v` in from the
//! street to the south. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/poplar-st-446.md`.

mod back;
mod front;
mod row;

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
    numbers: &["R073-0406"],
    address: "446 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the lines between its four parts, heights and slopes of the roofs, the roofs behind, and what stands on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: windows with small gables, cornices, the year 1890 three times, shop fronts and their paints, a laboratory's sign",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 1 July 2025, with sizes scaled from the measured walls to about 0.3 m",
        },
        Evidence {
            what: "Open porches behind",
            known: Known::Seen,
            from: "The assessor's sketch and the county aerial photo of 2025",
        },
        Evidence {
            what: "How the porches and the stair towers behind are built, and the walls at the sides and back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(306.0, 366.0),
    open_ground: false,

    cellars: || front::DOORWAYS.iter().map(|plan| (SITE.outline(plan), STOOP)).collect(),
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.03, 0.0, TALL, SHALLOW]), 8.7),
            (SITE.plan([TALL, 0.0, END, SHALLOW]), 6.4),
        ]
    },

    contents: |s| {
        front::draw(s);
        row::draw(s);
        back::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -6.0;
const STOOP: f32 = -5.4;
/// Where the tall part, and then each of the three lower shops, ends.
const TALL: f32 = 9.35;
const ENDS: [f32; 4] = [TALL, 17.0, 24.7, END];
const END: f32 = 32.4;
const SHALLOW: f32 = 25.6;

const BRICK: Ink = C(0x7c3d36);
const OLD_BRICK: Ink = C(0x6c443a);
const DARK_BRICK: Ink = C(0x5a322c);
const CREAM: Ink = C(0xd0c496);
const PALE: Ink = C(0xcfcbbb);
const OLIVE: Ink = C(0x7f7c52);
const SAGE: Ink = C(0x9a9a78);
const MAROON: Ink = C(0x7a3338);
const GLASS: Ink = C(0x33404d);
const BLIND: Ink = C(0x8fa0ae);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(322.6, 352.1, 180.0));

/// A sash in a cream casing.
fn cased(s: &mut Scene, f: Face, o: &Gap, panes: [usize; 2], blind: Option<(Ink, f32)>) {
    casing(s, CREAM, f, o, 0.09);
    glazed(
        s,
        f,
        &o.inset(0.09),
        0.15,
        Sash {
            frame: MAROON,
            glass: GLASS,
            panes,
            blind,
        },
    );
}
