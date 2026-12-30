//! 570 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0273"],
    address: "570 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(80.6, -1.2), vec2(71.8, -0.9)],
        depth: 0.0,
        storeys: 3,
        wall: Mat::Lemon,
        base: Mat::Lemon,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Corbels,
        street: Street::Arches,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
