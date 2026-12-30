//! 152 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0068"],
    address: "152 New St",
    fronts: &[StreetFront {
        line: [vec2(-317.0, -291.2), vec2(-316.9, -260.2)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::Terracotta,
        base: Mat::Terracotta,
        trim: Mat::Metal,
        windows: Windows::Wide,
        count: 5,
        top: Top::Line,
        street: Street::Door,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
