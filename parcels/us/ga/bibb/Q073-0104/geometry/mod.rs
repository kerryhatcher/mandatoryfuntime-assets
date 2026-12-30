//! 353 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0104"],
    address: "353 College St",
    fronts: &[StreetFront {
        line: [vec2(-1016.3, 173.7), vec2(-1023.8, 151.2)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 5,
        top: Top::Cornice,
        street: Street::Portico,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
