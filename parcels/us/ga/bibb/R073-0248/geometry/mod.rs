//! 314 and 318 2nd Street: two shops on one lot.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0248"],
    address: "314-318 2nd St",
    buildings: &[&SALON_BUILDING, &BARBER_BUILDING],
    ..Parcel::EMPTY
};

/// Yellow paint over three white arches.
static SALON_BUILDING: Building<'static> = Building {
    outline: SALON,
    height: 9.5,
    storeys: 2,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: |out| out.x < -0.9,
        mat: Mat::Lemon,
        base: Mat::Trim,
        trim: Mat::Slate,
        sign: "",
        upper: Upper::Sashes(&[0.36, 0.60, 0.84], 1.0, 1.9),
        parapet: &[(0.0, 1.0, 0.25)],
        crown: Crown::Corbels,
        street: &[
            (0.10, 0.34, Opening::Arch),
            (0.38, 0.62, Opening::Arch),
            (0.66, 0.90, Opening::Arch),
        ],
    }),
};

static BARBER_BUILDING: Building<'static> = Building {
    outline: BARBER,
    height: 9.6,
    storeys: 2,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: |out| out.x < -0.9,

        mat: Mat::Maroon,
        base: Mat::Trim,
        trim: Mat::Trim,
        sign: "CLIPPER CRICKET",
        upper: Upper::Sashes(&[0.24, 0.52, 0.80], 1.0, 1.9),
        parapet: &[],
        crown: Crown::Corbels,
        street: &[(0.12, 0.28, Opening::Door), (0.30, 0.92, Opening::Window)],
    }),
};
