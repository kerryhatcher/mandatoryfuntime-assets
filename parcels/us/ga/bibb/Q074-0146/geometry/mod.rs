//! 877 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0146"],
    address: "877 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-461.1, -56.0), vec2(-454.4, -56.1)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Plum,
        base: Mat::Plum,
        trim: Mat::Cream,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
