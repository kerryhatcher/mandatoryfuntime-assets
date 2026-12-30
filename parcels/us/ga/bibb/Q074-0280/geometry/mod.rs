//! 974 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0280"],
    address: "974 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(-608.5, 182.5), vec2(-613.8, 173.6)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 6,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
