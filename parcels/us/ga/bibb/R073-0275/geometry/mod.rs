//! 473 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0275"],
    address: "473 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(257.5, 129.5), vec2(263.1, 129.4)],
        depth: 41.2,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::Line,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
