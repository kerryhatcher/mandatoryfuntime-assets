//! 502 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0267"],
    address: "502 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(168.0, -3.7), vec2(152.5, -3.8)],
        depth: 18.1,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::Cream,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Corbels,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
