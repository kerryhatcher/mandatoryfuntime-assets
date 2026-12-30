//! 363 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0222"],
    address: "363 New St",
    fronts: &[StreetFront {
        line: [vec2(-349.6, 96.6), vec2(-349.7, 73.5)],
        depth: 0.0,
        storeys: 11,
        wall: Mat::RedBrick,
        base: Mat::Concrete,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
