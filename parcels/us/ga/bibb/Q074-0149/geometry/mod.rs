//! 841 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0149"],
    address: "841 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-413.3, -53.9), vec2(-397.7, -54.3)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Buff,
        base: Mat::Cream,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Cornice,
        street: Street::Portico,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
