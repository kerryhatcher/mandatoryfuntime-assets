//! 811 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0151"],
    address: "811 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-369.0, -54.3), vec2(-344.9, -54.3)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Buff,
        base: Mat::Buff,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Gable,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
