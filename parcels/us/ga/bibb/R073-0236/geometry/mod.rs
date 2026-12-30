//! 351-355 Cotton Avenue.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0236"],
    address: "351-355 Cotton Ave",
    fronts: &[StreetFront {
        line: [vec2(-45.4, 79.0), vec2(-37.2, 66.7)],
        depth: 21.6,
        storeys: 2,
        wall: Mat::Buff,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
