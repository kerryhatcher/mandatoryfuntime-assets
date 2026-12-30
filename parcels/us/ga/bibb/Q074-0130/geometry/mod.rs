//! 230 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0130"],
    address: "230 New St",
    fronts: &[StreetFront {
        line: [vec2(-311.5, -169.0), vec2(-311.3, -157.2)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::Charcoal,
        base: Mat::Charcoal,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
