//! 340 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0620"],
    address: "340 College St",
    fronts: &[StreetFront {
        line: [vec2(-984.2, 97.0), vec2(-980.4, 110.3)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Cornice,
        street: Street::Portico,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
