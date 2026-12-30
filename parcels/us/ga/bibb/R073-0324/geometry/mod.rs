//! 430 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0324"],
    address: "430 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(313.7, 165.8), vec2(305.3, 166.0)],
        depth: 0.0,
        storeys: 3,
        wall: Mat::RedBrick,
        base: Mat::Terracotta,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 4,
        top: Top::Cornice,
        street: Street::Arches,
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
