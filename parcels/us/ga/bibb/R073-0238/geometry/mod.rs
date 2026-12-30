//! The Otis Redding Museum.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0238"],
    address: "333 Cotton Ave",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Buff brick with six small windows and white stone piers.
static BUILDING: Building<'static> = Building {
    outline: MUSEUM,
    height: 8.8,
    storeys: 2,
    start: 0.0,
    wall: Mat::GreyBrick,
    front: Some(Front {
        faces: faces_plaza,

        mat: Mat::GreyBrick,
        base: Mat::Stone,
        trim: Mat::Trim,
        sign: "THE POCKET SOUL MUSEUM",
        upper: Upper::Sashes(&[0.13, 0.28, 0.43, 0.57, 0.72, 0.86], 0.95, 1.6),
        parapet: &[(0.0, 0.06, 0.5), (0.3, 0.7, 0.45), (0.38, 0.62, 0.75), (0.94, 1.0, 0.5)],
        crown: Crown::Diamonds,
        street: &[
            (0.05, 0.40, Opening::Window),
            (0.44, 0.56, Opening::Door),
            (0.60, 0.95, Opening::Window),
        ],
    }),
};
