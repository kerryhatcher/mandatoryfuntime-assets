//! 144 New Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0047"],
    address: "144 New St",
    fronts: &[StreetFront {
        line: [vec2(-317.2, -311.6), vec2(-317.1, -301.4)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::TanBrick,
        base: Mat::TanBrick,
        trim: Mat::Metal,
        windows: Windows::None,
        count: 0,
        top: Top::Line,
        street: Street::Awning(Mat::Cream),
        roof: Roof::Flat,
    }],
    ..Parcel::EMPTY
};
