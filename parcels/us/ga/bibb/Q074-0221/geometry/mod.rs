//! 379 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0221"],
    address: "379 New St",
    fronts: &[StreetFront {
        line: [vec2(-342.1, 114.1), vec2(-342.1, 103.4)],
        depth: 21.1,
        storeys: 2,
        wall: Mat::Cream,
        base: Mat::Cream,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 5,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
