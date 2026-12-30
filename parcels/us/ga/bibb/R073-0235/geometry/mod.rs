//! 361 Cotton Avenue.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0235"],
    address: "361 Cotton Ave",
    fronts: &[StreetFront {
        line: [vec2(-53.9, 91.7), vec2(-45.4, 79.0)],
        depth: 18.6,
        storeys: 2,
        wall: Mat::Lemon,
        base: Mat::Lemon,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Line,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
