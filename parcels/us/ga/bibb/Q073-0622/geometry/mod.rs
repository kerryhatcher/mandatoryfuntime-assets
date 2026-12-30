//! 358 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0622"],
    address: "358 College St",
    fronts: &[StreetFront {
        line: [vec2(-970.1, 144.3), vec2(-966.6, 156.1)],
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
