//! 425 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0715"],
    address: "425 New St",
    fronts: &[StreetFront {
        line: [vec2(-346.9, 203.0), vec2(-346.8, 195.1)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Sage,
        base: Mat::Sage,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 1,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
