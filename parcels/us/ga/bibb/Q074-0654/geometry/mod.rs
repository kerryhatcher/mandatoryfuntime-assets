//! 174-176 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0654"],
    address: "174-176 New St",
    fronts: &[StreetFront {
        line: [vec2(-315.7, -256.3), vec2(-315.9, -245.2)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::TanBrick,
        base: Mat::TanBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Door,
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
