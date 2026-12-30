//! 347 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0089"],
    address: "347 College St",
    fronts: &[StreetFront {
        line: [vec2(-1031.2, 139.1), vec2(-1039.7, 108.3)],
        depth: 0.0,
        storeys: 8,
        wall: Mat::Maroon,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 9,
        top: Top::Cornice,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
