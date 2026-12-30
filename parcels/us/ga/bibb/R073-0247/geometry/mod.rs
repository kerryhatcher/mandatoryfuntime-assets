//! The Washington Lofts, at the corner of Mulberry Street and 2nd Street.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0247"],
    address: "582 Mulberry St",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Across 2nd Street, from the county's photos: the Washington Lofts on the corner.
static BUILDING: Building<'static> = Building {
    outline: LOFTS,
    height: 13.3,
    storeys: 3,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: |out| out.z < -0.9,
        mat: Mat::RedBrick,
        base: Mat::RedBrick,
        trim: Mat::Navy,
        sign: "",
        upper: Upper::Sashes(
            &[
                0.04, 0.12, 0.19, 0.27, 0.35, 0.43, 0.54, 0.61, 0.68, 0.75, 0.82, 0.89, 0.96,
            ],
            1.0,
            2.0,
        ),
        parapet: &[(0.12, 0.65, 0.5)],
        crown: Crown::Corbels,
        street: &[
            (0.02, 0.06, Opening::Window),
            (0.10, 0.14, Opening::Window),
            (0.17, 0.21, Opening::Window),
            (0.25, 0.29, Opening::Window),
            (0.33, 0.37, Opening::Window),
            (0.41, 0.45, Opening::Door),
            (0.52, 0.56, Opening::Door),
            (0.59, 0.63, Opening::Window),
            (0.66, 0.70, Opening::Window),
            (0.73, 0.77, Opening::Door),
            (0.80, 0.84, Opening::Window),
            (0.87, 0.91, Opening::Window),
            (0.93, 0.98, Opening::Door),
        ],
    }),
};
