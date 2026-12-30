//! 553 Cherry Street. The number is that of one unit, A2. Each unit in the building is a parcel.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0447"],
    address: "553 Cherry St",
    fronts: &[StreetFront {
        line: [vec2(95.3, 130.3), vec2(101.9, 130.3)],
        depth: 24.5,
        storeys: 2,
        wall: Mat::Stone,
        base: Mat::Stone,
        trim: Mat::Trim,
        windows: Windows::Arched,
        count: 2,
        top: Top::Cornice,
        street: Street::Awning(Mat::Metal),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
