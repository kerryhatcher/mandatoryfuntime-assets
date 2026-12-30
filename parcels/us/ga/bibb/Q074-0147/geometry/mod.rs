//! 871 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0147"],
    address: "871 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-451.0, -55.8), vec2(-444.0, -56.1)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Porch(2),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
