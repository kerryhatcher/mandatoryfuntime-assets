//! 574 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0252"],
    address: "574 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(77.7, 69.6), vec2(70.6, 69.7)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::DarkCloth,
        windows: Windows::Sash,
        count: 3,
        top: Top::Corbels,
        street: Street::Awning(Mat::DarkCloth),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
