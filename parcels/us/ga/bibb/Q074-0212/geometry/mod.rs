//! 887 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0212"],
    address: "887 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(-483.6, 133.7), vec2(-477.6, 133.7)],
        depth: 18.5,
        storeys: 2,
        wall: Mat::PaintGrey,
        base: Mat::PaintGrey,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
