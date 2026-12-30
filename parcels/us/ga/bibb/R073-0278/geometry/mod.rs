//! 425 Cherry Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0278"],
    address: "425 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(311.3, 132.2), vec2(321.0, 132.6)],
        depth: 0.0,
        storeys: 2,
        wall: Mat::Lemon,
        base: Mat::Lemon,
        trim: Mat::Maroon,
        windows: Windows::Sash,
        count: 5,
        top: Top::Line,
        street: Street::Awning(Mat::DarkCloth),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
