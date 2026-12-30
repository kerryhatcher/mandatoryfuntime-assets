//! 811 Cherry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0712"],
    address: "811 Cherry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(-388.6, 220.2), vec2(-377.5, 219.6)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::Cream,
        base: Mat::Cream,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
