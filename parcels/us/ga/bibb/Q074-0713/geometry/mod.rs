//! 449 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0713"],
    address: "449 New St",
    fronts: &[StreetFront {
        line: [vec2(-347.1, 227.0), vec2(-347.0, 219.0)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::PaintGrey,
        base: Mat::PaintGrey,
        trim: Mat::Trim,
        windows: Windows::Wide,
        count: 1,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
