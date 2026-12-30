//! 330 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0433"],
    address: "330 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(440.3, -18.4), vec2(386.7, -18.7)],
        depth: 0.0,
        storeys: 6,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 8,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
