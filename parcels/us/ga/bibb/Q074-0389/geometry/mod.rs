//! 676 Cherry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0389"],
    address: "676 Cherry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(-75.3, 236.2), vec2(-94.5, 235.8)],
        depth: 31.3,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Bark,
        windows: Windows::None,
        count: 0,
        top: Top::None,
        street: Street::Arches,
        roof: Roof::AsMapped,
    }],
    ..Parcel::EMPTY
};
