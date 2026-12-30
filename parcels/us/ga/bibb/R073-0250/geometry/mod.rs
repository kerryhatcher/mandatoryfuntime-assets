//! The pizzeria on 2nd Street, at the lane.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0250"],
    address: "336 2nd St",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Red brick, with a dark shopfront and a red one at the lane.
static BUILDING: Building<'static> = Building {
    outline: PIZZERIA,
    height: 9.2,
    storeys: 2,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: |out| out.x < -0.9,
        mat: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Cream,
        sign: "",
        upper: Upper::Sashes(&[0.10, 0.21, 0.32, 0.62, 0.75, 0.88], 1.0, 2.0),
        parapet: &[(0.0, 0.04, 0.4), (0.44, 0.52, 0.4), (0.92, 1.0, 0.4)],
        crown: Crown::Corbels,
        street: &[
            (0.05, 0.36, Opening::Window),
            (0.42, 0.50, Opening::Door),
            (0.55, 0.84, Opening::Awning(Mat::RedCloth)),
            (0.86, 0.95, Opening::Door),
        ],
    }),
};
