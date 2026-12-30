//! 175 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0107"],
    address: "175 New St",
    fronts: &[StreetFront {
        line: [vec2(-353.0, -237.9), vec2(-353.3, -258.2)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Sage,
        base: Mat::Sage,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Line,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
