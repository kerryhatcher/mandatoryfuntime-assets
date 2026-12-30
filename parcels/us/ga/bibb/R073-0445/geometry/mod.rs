//! 566 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0445"],
    address: "566 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(81.2, 166.0), vec2(71.7, 166.0)],
        depth: 53.1,
        storeys: 3,
        wall: Mat::Stone,
        base: Mat::Charcoal,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
