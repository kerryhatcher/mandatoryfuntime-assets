//! 192 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0126"],
    address: "192 New St",
    fronts: &[StreetFront {
        line: [vec2(-317.1, -243.5), vec2(-317.0, -230.7)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::None,
        count: 0,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
