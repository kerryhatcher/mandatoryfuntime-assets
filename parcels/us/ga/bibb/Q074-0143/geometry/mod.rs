//! 895 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0143"],
    address: "895 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(-499.9, -64.5), vec2(-500.6, -56.2)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Ivy,
        base: Mat::Ivy,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::None,
        street: Street::Porch(2),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
