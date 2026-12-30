//! 372 College Street.

use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0601"],
    address: "372 College St",
    fronts: &[StreetFront {
        line: [vec2(-964.5, 167.7), vec2(-963.1, 172.2)],
        depth: 0.0,
        storeys: 1,
        wall: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Trim,
        windows: Windows::Sash,
        count: 2,
        top: Top::None,
        street: Street::Porch(1),
        roof: Roof::GreenTile,
    }],
    ..Parcel::EMPTY
};
