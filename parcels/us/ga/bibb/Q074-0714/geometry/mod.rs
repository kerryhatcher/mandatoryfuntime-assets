//! 435 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0714"],
    address: "435 New St",
    fronts: &[StreetFront {
        line: [vec2(-347.0, 214.4), vec2(-346.9, 206.5)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
