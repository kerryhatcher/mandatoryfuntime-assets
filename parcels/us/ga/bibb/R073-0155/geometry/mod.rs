//! 301 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0155"],
    address: "301 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(472.1, -57.1), vec2(488.1, -57.4)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 5,
        top: Top::Cornice,
        street: Street::Arches,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
