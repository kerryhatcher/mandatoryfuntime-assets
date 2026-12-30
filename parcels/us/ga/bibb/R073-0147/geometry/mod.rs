//! 375 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0147"],
    address: "375 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(426.9, -54.1), vec2(436.1, -54.1)],
        depth: 20.5,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::None,
        count: 0,
        top: Top::Line,
        street: Street::Awning(Mat::Cream),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
