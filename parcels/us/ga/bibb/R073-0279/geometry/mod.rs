//! 415 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0279"],
    address: "415 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(323.5, 132.6), vec2(333.7, 132.7)],
        depth: 32.2,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 3,
        top: Top::Line,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
