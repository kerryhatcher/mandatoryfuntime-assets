//! 808 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0198"],
    address: "808 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-344.4, 3.3), vec2(-352.4, 3.1)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::Cornice,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
