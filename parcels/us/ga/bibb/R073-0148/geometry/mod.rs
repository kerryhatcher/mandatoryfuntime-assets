//! 363 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0148"],
    address: "363 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(436.1, -54.1), vec2(441.8, -54.1)],
        depth: 20.5,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::Line,
        street: Street::Awning(Mat::Cream),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
