//! 457 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0648"],
    address: "457 New St",
    fronts: &[StreetFront {
        line: [vec2(-348.4, 268.5), vec2(-348.2, 263.4)],
        depth: 8.8,
        storeys: 3,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 2,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
