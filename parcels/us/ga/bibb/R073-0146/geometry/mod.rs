//! 389 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0146"],
    address: "389 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(385.6, -54.1), vec2(426.9, -54.1)],
        depth: 20.5,
        storeys: 4,
        wall: Mat::Maroon,
        base: Mat::Maroon,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 5,
        top: Top::Cornice,
        street: Street::Awning(Mat::Cream),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
