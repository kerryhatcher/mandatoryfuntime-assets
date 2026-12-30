//! 424 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0323"],
    address: "424 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(321.7, 166.0), vec2(313.7, 166.0)],
        depth: 61.5,
        storeys: 2,
        wall: Mat::Gold,
        base: Mat::Stone,
        trim: Mat::Gold,
        windows: Windows::None,
        count: 0,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
