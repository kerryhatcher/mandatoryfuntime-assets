//! 348 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0621"],
    address: "348 College St",
    fronts: &[StreetFront {
        line: [vec2(-980.1, 122.0), vec2(-976.0, 138.0)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::TanBrick,
        base: Mat::Stone,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
