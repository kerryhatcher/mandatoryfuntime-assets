//! 527 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0189"],
    address: "527 Mulberry St",
    fronts: &[StreetFront {
        line: [vec2(128.2, -59.1), vec2(135.4, -59.1)],
        depth: 17.2,
        storeys: 3,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Line,
        street: Street::Garage,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
