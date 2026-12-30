//! 713 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0139"],
    address: "713 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-244.1, -60.5), vec2(-226.3, -60.7)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Stone,
        base: Mat::Stone,
        trim: Mat::Stone,
        windows: Windows::Arched,
        count: 3,
        top: Top::None,
        street: Street::Arches,
        roof: Roof::AsMapped,
    }],
    ..Parcel::EMPTY
};
