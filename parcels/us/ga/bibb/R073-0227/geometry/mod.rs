//! 623 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0227"],
    address: "623 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(-30.8, 130.1), vec2(-24.6, 130.1)],
        depth: 20.1,
        storeys: 3,
        wall: Mat::Maroon,
        base: Mat::Trim,
        trim: Mat::Stone,
        windows: Windows::Sash,
        count: 3,
        top: Top::Corbels,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
