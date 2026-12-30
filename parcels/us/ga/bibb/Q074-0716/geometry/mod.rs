//! 413 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0716"],
    address: "413 New St",
    fronts: &[StreetFront {
        line: [vec2(-347.6, 193.2), vec2(-348.6, 182.9)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Cream,
        base: Mat::Cream,
        trim: Mat::Slate,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
