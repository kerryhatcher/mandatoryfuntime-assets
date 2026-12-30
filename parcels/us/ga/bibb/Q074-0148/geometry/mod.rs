//! 855 Mulberry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0148"],
    address: "855 Mulberry St",
    fronts: &[
        StreetFront {
            line: [vec2(-440.4, -57.2), vec2(-430.3, -57.4)],
            depth: 0.0,
            storeys: 3,
            wall: Mat::RedBrick,
            base: Mat::Stone,
            trim: Mat::Trim,
            windows: Windows::Sash,
            count: 2,
            top: Top::Cornice,
            street: Street::Arches,
            roof: Roof::Flat,
        },
        StreetFront {
            line: [vec2(-426.0, -57.8), vec2(-416.4, -58.0)],
            depth: 0.0,
            storeys: 3,
            wall: Mat::RedBrick,
            base: Mat::Stone,
            trim: Mat::Trim,
            windows: Windows::Sash,
            count: 2,
            top: Top::Cornice,
            street: Street::Arches,
            roof: Roof::Flat,
        },
    ],
    ..Parcel::EMPTY
};
