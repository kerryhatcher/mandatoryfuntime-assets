//! 482 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0367"],
    address: "482 New St",
    fronts: &[StreetFront {
        line: [vec2(-320.6, 266.4), vec2(-320.8, 273.9)],
        depth: 18.3,
        storeys: 2,
        wall: Mat::TanBrick,
        base: Mat::TanBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
