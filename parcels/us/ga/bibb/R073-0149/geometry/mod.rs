//! 351 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0149"],
    address: "351 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(441.8, -57.8), vec2(448.8, -64.2)],
        depth: 14.0,
        storeys: 2,
        wall: Mat::PaintGrey,
        base: Mat::PaintGrey,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Shop,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
