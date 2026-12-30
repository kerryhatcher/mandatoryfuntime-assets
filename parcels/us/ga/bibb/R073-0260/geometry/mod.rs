//! 562 Mulberry Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0260"],
    address: "562 Mulberry Street Ln",
    fronts: &[StreetFront {
        line: [vec2(101.8, 67.2), vec2(94.6, 67.2)],
        depth: 33.2,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 3,
        top: Top::Line,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
