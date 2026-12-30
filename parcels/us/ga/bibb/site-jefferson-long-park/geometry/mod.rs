//! Jefferson Long Park, between First Avenue, Pursley Street and Craft Street: a hill of lawns with ringed walks, a
//! pavilion below a curve of seats, a row of trees, and a community garden. It is named for Jefferson Franklin Long.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The walks lie on the surveyed ground. Sources are in `docs/research/jefferson-long-park.md`.

mod features;
mod garden;
mod stonework;

mod walks;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::Model,
            outdoors::{self, bench, lantern, round, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Jefferson Long Park, 436 Pursley Street",
    evidence: &[
        Evidence {
            what: "Lines of the walks, walls, steps, seats, beds, brick and pergola",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Heights of the ground and the pavilion's roof, and the place and size of each large tree",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Places of the lamps, benches, swings, bins and young trees",
            known: Known::Seen,
            from: "The aerial photo of 2025",
        },
        Evidence {
            what: "Colours of the paving, the pavilion's roof and the tops of the walls",
            known: Known::Seen,
            from: "The aerial photo of 2025",
        },
        Evidence {
            what: "Posts and ceiling of the pavilion, the stone in the walls, and the shapes of the lamps, benches, swings and pergola",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What grows in the garden",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Whether there is a sign with the park's name. None is drawn",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1771.5, 538.2),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        stonework::draw(s);
        features::draw(s);
        garden::draw(s);
    },
    ground: |s, tile| {
        walks::paint(s, tile);
        garden::paint(s, tile);
    },
};
