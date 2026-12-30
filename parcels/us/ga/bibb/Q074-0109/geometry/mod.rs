//! 153 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0109"],
    address: "153 New St",
    fronts: &[StreetFront {
        line: [vec2(-349.0, -279.2), vec2(-349.1, -290.9)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 3,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
