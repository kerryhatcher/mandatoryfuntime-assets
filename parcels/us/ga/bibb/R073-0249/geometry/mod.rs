//! The McEachern Art Center.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0249"],
    address: "332 2nd St",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// White paint and black stone under a grey gable.
static BUILDING: Building<'static> = Building {
    outline: ART_CENTER,
    height: 8.7,
    storeys: 2,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: |out| out.x < -0.9,

        mat: Mat::Trim,
        base: Mat::Charcoal,
        trim: Mat::Slate,
        sign: "PAPER KITE ART CENTER",
        upper: Upper::Sashes(&[0.08, 0.20, 0.33, 0.67, 0.80, 0.92], 0.9, 2.3),
        parapet: &[],
        crown: Crown::Gable(Mat::Slate),
        street: &[
            (0.11, 0.33, Opening::Window),
            (0.42, 0.55, Opening::Door),
            (0.61, 0.85, Opening::Window),
            (0.89, 0.97, Opening::Window),
        ],
    }),
};
