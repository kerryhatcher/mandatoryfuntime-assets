//! 654 Cherry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0400"],
    address: "654 Cherry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(-64.3, 236.4), vec2(-75.0, 236.2)],
        depth: 31.3,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Bark,
        windows: Windows::None,
        count: 0,
        top: Top::None,
        street: Street::Door,
        roof: Roof::AsMapped,
    }],
    ..Parcel::EMPTY
};
