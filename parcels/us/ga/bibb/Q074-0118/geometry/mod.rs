//! 141 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0118"],
    address: "141 New St",
    fronts: &[StreetFront {
        line: [vec2(-348.7, -299.7), vec2(-348.6, -318.7)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Metal,
        windows: Windows::Strips,
        count: 4,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
