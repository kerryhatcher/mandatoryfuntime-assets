//! 285 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q071-0678"],
    address: "285 College St",
    fronts: &[StreetFront {
        line: [vec2(-1065.8, 9.2), vec2(-1069.8, -5.9)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Sage,
        base: Mat::Sage,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
