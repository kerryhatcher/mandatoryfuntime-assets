//! 740 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0183"],
    address: "740 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-224.7, -2.0), vec2(-234.7, -1.9)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
