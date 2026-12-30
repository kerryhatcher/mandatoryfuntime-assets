//! The Great Temple Mound and the Lesser Temple Mound of Ocmulgee Mounds, of about the year 900 to 1200: the large one is some 17 m high from the
//! river's side, and one climbs it by a boardwalk and stairs of wood. What is left of the small one is beside the parking lot.
//!
//! Heights are above the lab's floor. Sources are in `docs/research/ocmulgee-mounds.md`.

mod grounds;

mod walk;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, vec2, vec3};

use super::{
    ocmulgee_earth_lodge::tuft,
    ocmulgee_visitor_center::board,
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{
    batch::contains,
    city::{
        world::{kit::Model, outdoors, parcel::*, runs::Dice},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Great and Lesser Temple Mounds, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The shapes and heights of the mounds and of the ground round them, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The course and the heights of the boardwalk, the stairs, their landings and the platform",
            known: Known::Measured,
            from: "The same survey and the county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The rails, posts and steps, the lawns and the tall grass",
            known: Known::Seen,
            from: "Photos of 2004 to 2018 on Wikimedia Commons, and the aerial photo",
        },
        Evidence {
            what: "What stands beside the gravel path, which the aerial photo shows only as a dark spot",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1585.0, -995.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        walk::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;
