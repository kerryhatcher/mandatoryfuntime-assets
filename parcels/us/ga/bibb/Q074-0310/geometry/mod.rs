//! 1059 Washington Avenue: a low house of about 1900 with a small gable over a porch along its whole front, and its rooms.
//!
//! Its own axes have `u` to the east along the street, from the western corner of the front wall, and `v` in from there to
//! the north. Heights are above the lab's floor, 103.0 m above sea level. The furniture is plain and made up: nothing of
//! those who live or lived here is shown. Sources are in `docs/research/washington-ave-1059.md`.

mod grounds;
mod outside;
mod rooms;

use std::sync::LazyLock;

use glam::Vec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
    washington_ave_1067::outside as near,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0310"],
    address: "1059 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, roofs, porch and the slope of the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Rooms, inner walls, doors, windows, kitchen and baths",
            known: Known::Measured,
            from: "Floor plan to scale in the planning packet of June 2022; its size agrees with the lidar. It shows what was planned",
        },
        Evidence {
            what: "Front and east side before the work: gable, brick and boards, windows, door",
            known: Known::Seen,
            from: "Photos in the planning packet of June 2022",
        },
        Evidence {
            what: "Yellow paint, white trim, square posts, new door and windows",
            known: Known::Guess,
            from: "Approved in June 2022. The new roof is on the aerial photo of 2025, the rest was not seen",
        },
        Evidence {
            what: "Pole in front, wall at the drop in the east",
            known: Known::Seen,
            from: "County aerial photo of 2025, lidar survey GA_Central_5_2018, and the photos and the list of work in the planning packet of June 2022",
        },
        Evidence {
            what: "Iron rails on that wall, and the iron fence to the house next door",
            known: Known::Guess,
            from: "Asked for in the planning packet of June 2022; no photo shows them done",
        },
        Evidence {
            what: "Guard rail, meter, box under it",
            known: Known::Seen,
            from: "Photos in the planning packet of June 2022",
        },
        Evidence {
            what: "Doorways are wider than on the plan, so that a player fits. Colours inside, furniture, the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-742.8, 407.0),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || {
        vec![
            (SITE.plan([-0.2, PORCH - 0.2, WIDE + 0.2, 7.2]), RIDGE),
            (SITE.plan([-0.2, 7.2, WIDE + 0.2, DEEP + 0.25]), 34.55),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: |s, tile| {
        s.lay(
            tile,
            Mat::Concrete,
            &SITE.plan([-0.2, -6.4, WIDE - 0.2, PORCH - 0.02]),
            1,
        )
    },
};

const WIDE: f32 = 9.15;
const DEEP: f32 = 9.96;
const PORCH: f32 = -1.6;
const FOOT: f32 = 26.2;
const STOOP: f32 = 30.8;
const FLOOR: f32 = 30.9;

/// The top of the walls under the eaves, and the ridge with its place.
const HEAD: f32 = 33.42;
const RIDGE: f32 = 36.45;
const CREST: f32 = 4.3;
const THICK: f32 = 0.15;
/// The middle of the front door, half its width, and its height.
const DOOR: f32 = 5.3;
const HALF: f32 = 0.52;
const HIGH: f32 = 2.1;

/// The top of the roof at a place from the front to the back: it is less steep at the back.
fn roof(v: f32) -> f32 {
    if v < CREST {
        RIDGE - 0.58 * (CREST - v)
    } else if v < 7.2 {
        RIDGE - 0.655 * (v - CREST)
    } else {
        34.55 - 0.36 * (v - 7.2)
    }
}

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-745.61, 413.36, -18.2));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});

const YELLOW: Ink = C(0xe6cf86);
const LINE: Ink = C(0xc4ae69);
const TRIM: Ink = C(0xf2f0ea);
const SHINGLE: Ink = C(0x5c666b);
