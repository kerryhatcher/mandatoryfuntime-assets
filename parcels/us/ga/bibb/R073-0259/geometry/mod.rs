//! 557 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0259"],
    address: "557 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(87.8, 130.3), vec2(95.0, 130.3)],
        depth: 30.4,
        storeys: 2,
        wall: Mat::PaintGrey,
        base: Mat::Charcoal,
        trim: Mat::PaintGrey,
        windows: Windows::Sash,
        count: 3,
        top: Top::Cornice,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
