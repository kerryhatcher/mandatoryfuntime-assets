//! 871 Cherry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0707"],
    address: "871 Cherry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(-435.5, 212.2), vec2(-444.1, 212.9)],
        depth: 0.0,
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
