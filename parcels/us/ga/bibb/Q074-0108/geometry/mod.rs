//! 169 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0108"],
    address: "169 New St",
    fronts: &[StreetFront {
        line: [vec2(-351.9, -261.4), vec2(-352.4, -272.9)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::Stone,
        base: Mat::Stone,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
