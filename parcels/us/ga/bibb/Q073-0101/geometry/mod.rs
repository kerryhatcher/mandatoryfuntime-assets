//! 389 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0101"],
    address: "389 College St",
    fronts: &[StreetFront {
        line: [vec2(-999.8, 227.1), vec2(-1004.3, 212.4)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Lemon,
        base: Mat::Lemon,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 5,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
