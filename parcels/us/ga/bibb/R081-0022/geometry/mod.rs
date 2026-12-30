//! 453 Poplar Street Lane.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R081-0022"],
    address: "453 Poplar Street Ln",
    fronts: &[StreetFront {
        line: [vec2(277.1, 417.7), vec2(286.7, 417.4)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Cream,
        windows: Windows::Sash,
        count: 4,
        top: Top::Line,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
