//! 562 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0444"],
    address: "562 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(90.9, 166.0), vec2(81.4, 166.0)],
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
