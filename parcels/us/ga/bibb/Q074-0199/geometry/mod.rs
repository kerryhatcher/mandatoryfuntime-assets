//! 830 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0199"],
    address: "830 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-373.0, 3.6), vec2(-389.3, 3.8)],
        depth: 0.0,
        storeys: 3,
        wall: Mat::PaintGrey,
        base: Mat::PaintGrey,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 5,
        top: Top::Cornice,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
