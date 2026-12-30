//! 525 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0269"],
    address: "525 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(136.6, 60.1), vec2(109.7, 60.2)],
        depth: 24.0,
        storeys: 3,
        wall: Mat::Cream,
        base: Mat::Cream,
        trim: Mat::Metal,
        windows: Windows::Wide,
        count: 5,
        top: Top::None,
        street: Street::Garage,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
