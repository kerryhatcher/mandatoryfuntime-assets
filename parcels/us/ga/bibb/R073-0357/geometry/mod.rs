//! 552 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0357"],
    address: "552 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(102.9, 165.9), vec2(91.2, 166.0)],
        depth: 53.1,
        storeys: 3,
        wall: Mat::Stone,
        base: Mat::Charcoal,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 5,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
