//! 439 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0174"],
    address: "439 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(297.7, -68.5), vec2(306.3, -68.5)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Metal,
        windows: Windows::None,
        count: 0,
        top: Top::Line,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
