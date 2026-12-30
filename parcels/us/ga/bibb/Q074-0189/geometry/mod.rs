//! 332 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0189"],
    address: "332 New St",
    fronts: &[StreetFront {
        line: [vec2(-317.0, 39.5), vec2(-317.0, 48.0)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::PaleBlue,
        base: Mat::PaleBlue,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
