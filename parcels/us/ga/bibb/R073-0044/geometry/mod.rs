//! 120 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0044"],
    address: "120 New St",
    fronts: &[StreetFront {
        line: [vec2(-309.4, -341.1), vec2(-310.0, -328.4)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::Bark,
        trim: Mat::Ivy,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Awning(Mat::RedCloth),
        roof: Roof::Gable,
    }],
    ..Parcel::EMPTY
};
