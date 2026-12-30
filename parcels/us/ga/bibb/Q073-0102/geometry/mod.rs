//! 381 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0102"],
    address: "381 College St",
    fronts: &[StreetFront {
        line: [vec2(-1007.4, 205.4), vec2(-1010.5, 194.2)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::Cornice,
        street: Street::Portico,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
