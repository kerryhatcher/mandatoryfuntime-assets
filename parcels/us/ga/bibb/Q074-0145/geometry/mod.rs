//! 883 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0145"],
    address: "883 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-471.2, -55.6), vec2(-465.5, -55.8)],
        depth: 18.6,
        storeys: 2,
        wall: Mat::Cream,
        base: Mat::Cream,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(2),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
