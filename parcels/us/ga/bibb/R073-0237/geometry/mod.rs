//! Braddock's.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0237"],
    address: "347 Cotton Ave",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Brown brick, three wide windows a floor, and a hooded side door.
static BUILDING: Building<'static> = Building {
    outline: CASK,
    height: 14.2,
    storeys: 3,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: faces_plaza,

        mat: Mat::TanBrick,
        base: Mat::TanBrick,
        trim: Mat::Trim,
        sign: "COPPER FINCH CORNER",
        upper: Upper::Sashes(&[0.2, 0.52, 0.82], 2.2, 2.3),
        parapet: &[(0.02, 0.98, 0.9)],
        crown: Crown::Cornice,
        street: &[(0.09, 0.62, Opening::Window), (0.76, 0.89, Opening::HoodedDoor)],
    }),
};
