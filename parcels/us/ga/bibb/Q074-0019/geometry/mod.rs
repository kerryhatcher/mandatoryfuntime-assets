//! 334 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0019"],
    address: "334 College St",
    fronts: &[
        StreetFront {
            line: [vec2(-984.8, 82.6), vec2(-982.3, 89.5)],
            depth: 0.0,
            storeys: 2,
            wall: Mat::Trim,
            base: Mat::Trim,
            trim: Mat::Trim,
            windows: Windows::Sash,
            count: 2,
            top: Top::Cornice,
            street: Street::Porch(1),
            roof: Roof::Flat,
        },
        StreetFront {
            line: [vec2(-985.4, 75.7), vec2(-983.1, 82.0)],
            depth: 0.0,
            storeys: 2,
            wall: Mat::Trim,
            base: Mat::Trim,
            trim: Mat::Trim,
            windows: Windows::Sash,
            count: 1,
            top: Top::Cornice,
            street: Street::Porch(1),
            roof: Roof::Flat,
        },
    ],
    ..Parcel::EMPTY
};
