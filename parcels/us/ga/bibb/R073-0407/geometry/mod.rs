//! 515 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0407"],
    address: "515 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(135.4, -59.1), vec2(168.7, -59.3)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::Buff,
        trim: Mat::Stone,
        windows: Windows::Ribbon,
        count: 0,
        top: Top::Line,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
