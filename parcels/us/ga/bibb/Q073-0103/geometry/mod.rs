//! 373 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0103"],
    address: "373 College St",
    fronts: &[StreetFront {
        line: [vec2(-1012.3, 189.5), vec2(-1015.8, 177.9)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Buff,
        base: Mat::Buff,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
