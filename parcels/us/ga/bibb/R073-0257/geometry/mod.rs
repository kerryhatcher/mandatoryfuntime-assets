//! 571 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0257"],
    address: "571 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(71.3, 130.4), vec2(78.8, 130.4)],
        depth: 30.4,
        storeys: 2,
        wall: Mat::PaleBlue,
        base: Mat::PaintGrey,
        trim: Mat::Trim,
        windows: Windows::Arched,
        count: 3,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
