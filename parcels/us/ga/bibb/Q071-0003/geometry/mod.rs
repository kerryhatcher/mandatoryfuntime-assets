//! 275 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q071-0003"],
    address: "275 College St",
    fronts: &[StreetFront {
        line: [vec2(-1072.1, -13.1), vec2(-1075.4, -22.7)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Hip,
    }],
    ..Parcel::EMPTY
};
