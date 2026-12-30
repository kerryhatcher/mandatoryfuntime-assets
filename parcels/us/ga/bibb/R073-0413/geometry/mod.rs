//! 544 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0413"],
    address: "544 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(104.6, -3.4), vec2(126.1, -3.9)],
        depth: 40.0,
        storeys: 10,
        wall: Mat::TanBrick,
        base: Mat::Stone,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
