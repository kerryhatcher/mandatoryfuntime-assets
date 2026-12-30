//! 841 Cherry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0710"],
    address: "841 Cherry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(-406.0, 220.0), vec2(-392.6, 218.6)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Trim,
        base: Mat::Trim,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
