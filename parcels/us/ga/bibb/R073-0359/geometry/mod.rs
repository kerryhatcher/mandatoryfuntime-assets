//! 588 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0359"],
    address: "588 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(56.7, 166.1), vec2(47.7, 166.2)],
        depth: 23.4,
        storeys: 2,
        wall: Mat::Plum,
        base: Mat::Plum,
        trim: Mat::Trim,
        windows: Windows::Bays,
        count: 2,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
