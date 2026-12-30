//! 448 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0283"],
    address: "448 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(371.6, -3.4), vec2(298.2, -5.5)],
        depth: 0.0,
        storeys: 6,
        wall: Mat::Stone,
        base: Mat::Stone,
        trim: Mat::Stone,
        windows: Windows::Decks,
        count: 0,
        top: Top::None,
        street: Street::Garage,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
