//! 401 Poplar Street: a long brick building on the boulevard, with shops below and rooms above.
//!
//! Its own axes have `u` to the north along Martin Luther King Jr. Boulevard from the corner of Poplar Street, and
//! `v` in from the boulevard to the west. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/poplar-st-401.md`.

mod front;
mod sides;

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
    numbers: &["R073-0338"],
    address: "401 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the green hipped roof, the flat roof of the north part, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The first 22 m of the boulevard front: windows, chimneys, yellow corner, painted ground floor, four shops, tables",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 8 July 2025, with sizes scaled from the chimneys, which the aerial photo shows too",
        },
        Evidence {
            what: "The rest of that front, and the other sides",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(349.0, 280.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, TALL, BACK]), 5.0),
            (SITE.plan([TALL, 0.0, END, WEST]), 4.2),
        ]
    },

    contents: |s| {
        front::draw(s);
        sides::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -6.1;
/// Where the part under the green roof ends, and the whole; and how deep each is.
const TALL: f32 = 36.0;
const END: f32 = 64.3;
const BACK: f32 = 10.3;
const WEST: f32 = 21.7;
/// The two picnic tables before the bar.
const TABLES: [[f32; 2]; 2] = [[2.4, -2.1], [5.4, -2.1]];

const BRICK: Ink = C(0x94493a);
const DARK_BRICK: Ink = C(0x6b362d);
const TAN: Ink = C(0xb08a4c);
const GREY: Ink = C(0x6a7480);
const NAVY: Ink = C(0x33365a);
const WHITE: Ink = C(0xcfcdc6);
const GLASS: Ink = C(0x333d48);
const CURTAIN: Ink = C(0xa9b4b8);
const TIN: Ink = C(0x67736b);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(354.2, 299.8, -90.0));

/// The storey over the shops: brick with sashes, over a band of dark teeth and grey paint.
fn storeys(s: &mut Scene, f: Face, u: [f32; 2], top: f32, windows: &[Gap], shops: &[Gap]) {
    brickwork(s, GREY, f, u, [FOOT, -0.62], 0.3, shops);
    slab(s, GREY, f, u, [-0.62, -0.5], [-0.3, 0.09]);
    slab(s, GREY, f, u, [-0.84, -0.76], [0.0, 0.05]);
    let count = ((u[1] - u[0]) / 0.24) as usize;
    for i in 0..count {
        let x = u[0] + (u[1] - u[0]) * (i as f32 + 0.5) / count as f32;
        slab(s, C(0x565f6a), f, [x - 0.05, x + 0.05], [-0.74, -0.63], [0.0, 0.07]);
    }
    brickwork(s, BRICK, f, u, [-0.5, top], 0.3, windows);
    for (i, w) in windows.iter().enumerate() {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: WHITE,
                glass: GLASS,
                panes: [1, 2],
                blind: if i % 6 == 5 { None } else { Some((CURTAIN, 1.0)) },
            },
        );
        slab(
            s,
            DARK_BRICK,
            f,
            [w.u - w.half - 0.12, w.u + w.half + 0.12],
            [w.foot - 0.12, w.foot - 0.01],
            [0.0, 0.08],
        );
        slab(
            s,
            C(0x8c7f6c),
            f,
            [w.u - w.half - 0.08, w.u + w.half + 0.08],
            [w.top() + 0.01, w.top() + 0.24],
            [0.0, 0.015],
        );
    }
}
