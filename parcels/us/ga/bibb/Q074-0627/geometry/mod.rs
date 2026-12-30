//! 745 Poplar Street: the old Al Sihah Shrine temple of 1931, a stone front with camels in its frieze, and behind it a hall
//! painted all over like an Egyptian temple. It has stood empty since 2004.
//!
//! Its own axes have `u` to the east along Poplar Street, from the corner of the front, and `v` in from the street to the
//! north. Heights are above the lab's floor, 103.0 m above sea level. The lobby, the hall, its gallery and the lounge can be
//! gone into. Sources are in `docs/research/poplar-st-745.md`.

mod front;
mod hall;
mod rooms;

use std::{f32::consts::TAU, sync::LazyLock};

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0627"],
    address: "745 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the heights of the four roofs, terrace, canopy, path and lawn",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front with its frieze of camels, winged moons, stepped tops and urns",
            known: Known::Seen,
            from: "Photos at abandonedsoutheast.com, 30 April 2026, and the Bibb County tax assessor's photo of 11 May 2022, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "Hall: columns, windows, beams, paintings, doors, gallery with its rail; stair with its red wall; lobby; lounge",
            known: Known::Seen,
            from: "Photos at abandonedsoutheast.com, 30 April 2026",
        },
        Evidence {
            what: "Heights of the floors, from the doors and windows that the photos of the inside and of the front both show",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The way from the lobby up to the hall, how deep lobby and lounge are, and the order of the painted figures",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The walls at the sides and the back. The rooms in the corners and under the hall and the ballroom of the 1950s behind it are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-233.0, 275.0),
    open_ground: false,

    cellars: Vec::new,
    doors: || rooms::doors().into(),

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, WIDE, BLOCK[1]]), 21.6),
            (SITE.plan(BLOCK), 23.2),
            (SITE.plan(BALLROOM), 12.9),
            (SITE.plan(CANOPY), 14.3),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground,
};

/// The front, and as `[u0, v0, u1, v1]` the block of the hall, the ballroom behind it, and the canopy over the drive.
const WIDE: f32 = 19.25;
const BLOCK: [f32; 4] = [-2.65, 14.2, 21.75, 34.9];
const BALLROOM: [f32; 4] = [-3.2, 34.9, 21.7, 63.7];
const CANOPY: [f32; 4] = [21.75, 14.0, 27.2, 21.5];
const FOOT: f32 = 3.8;
const MIDDLE: f32 = WIDE / 2.0;
/// The three bays between the towers.
const BAY: f32 = 2.63;
/// The floors: of the lobby, of the hall, and of the gallery with the lounge.
const LOBBY: f32 = 12.25;
const HALL: f32 = 13.65;
const GALLERY: f32 = 16.9;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-242.15, 299.4, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in rooms::doors() {
        m.stops(&door, false);
    }
    front::terrace(&mut m);

    m
});

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &SITE.plan([0.2, -18.4, WIDE - 0.2, -4.6]), 1);
    s.lay(tile, Mat::Asphalt, &SITE.plan([7.45, -18.6, 11.8, -4.55]), 2);
}

const STONE: Ink = C(0xbdb9ae);
const SHADE: Ink = C(0x9d998f);
const DARK: Ink = C(0x77736a);
const GLASS: Ink = C(0x4b5862);
const FRAME: Ink = C(0xc9c9c2);
