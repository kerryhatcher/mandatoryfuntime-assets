//! 484 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0296"],
    address: "484 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(287.4, -3.7), vec2(223.9, -3.6)],
        depth: 0.0,
        storeys: 5,
        wall: Mat::Buff,
        base: Mat::Buff,
        trim: Mat::Buff,
        windows: Windows::Ribbon,
        count: 0,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
