//! The empty block at 108 First Street, where the Macon Hilton, later a Ramada, stood until it was imploded on
//! 1 January 2025. The county means to build a hotel and convention centre here.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/first-street-hotel-site.md`.

use glam::{IVec2, vec2};

use crate::city::{
    world::{outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "108 First Street",
    evidence: &[
        Evidence {
            what: "Edges of the lot, which are those of the building that stood here",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, taken before the hotel came down, to about 0.5 m",
        },
        Evidence {
            what: "Bare graded earth from street to street, with a strip of weeds and bushes at the north end and a row of trees on Walnut Street",
            known: Known::Seen,
            from: "Drone photo of April 2026 in the Macon Melody",
        },
        Evidence {
            what: "Where each street tree and bush stands, and how tall it is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Height of the filled ground, which is taken straight across from the streets round it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: vec2(-120.0, -295.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        for (i, x) in (0..11).map(|i| (i, -145.0 + i as f32 * 4.3)) {
            let at = vec2(x, -368.6 + (i * 7 % 3) as f32 * 0.7);
            outdoors::shrub(s, at, 0.6 + (i * 5 % 4) as f32 * 0.2, Mat::DarkLeaf);
        }
    },
    ground: |s: &mut Scene, tile: IVec2| {
        s.lay(tile, Mat::Dirt, &LOT, 1);
        s.lay(tile, Mat::Lawn, &VERGE, 2);
    },
};

const LOT: [[f32; 2]; 4] = [[-150.6, -369.5], [-99.0, -372.5], [-90.9, -223.6], [-146.7, -220.8]];
/// The weeds along the north end.
const VERGE: [[f32; 2]; 4] = [[-150.6, -369.5], [-99.0, -372.5], [-98.7, -367.5], [-150.4, -364.5]];
