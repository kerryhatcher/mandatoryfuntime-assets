//! 453 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0649"],
    address: "453 New St",
    fronts: &[StreetFront {
        line: [vec2(-348.1, 259.6), vec2(-348.0, 243.8)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Lemon,
        base: Mat::Lemon,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Cornice,
        street: Street::Porch(1),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
