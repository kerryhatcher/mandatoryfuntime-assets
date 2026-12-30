//! The shop with the purple awning, which has the lab in it.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0239"],
    address: "325 Cotton Ave",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// The recess's sides, as shares of the shop's 11.7 m front.
const RECESS_LEFT: f32 = 0.5 - RECESS_X / 11.7;
const RECESS_RIGHT: f32 = 0.5 - 3.1 / 11.7;

/// Red brick with a stepped parapet, white stone below, and the purple awning.
static BUILDING: Building<'static> = Building {
    outline: AWNING_SHOP,
    height: 11.2,
    storeys: 2,
    start: 0.0,
    wall: Mat::RedBrick,
    front: Some(Front {
        faces: faces_plaza,
        mat: Mat::RedBrick,
        base: Mat::Stone,
        trim: Mat::Trim,
        sign: "",
        upper: Upper::Sashes(&[0.13, 0.27, 0.45, 0.59, 0.73, 0.87], 1.0, 1.9),
        parapet: &[
            (0.0, 0.07, 0.9),
            (0.31, 0.37, 1.3),
            (0.37, 0.64, 0.7),
            (0.64, 0.69, 1.0),
            (0.93, 1.0, 0.5),
        ],
        crown: Crown::Line,
        street: &[
            (RECESS_LEFT, RECESS_RIGHT, Opening::Gap(2.75)),
            (0.442, 0.558, Opening::Gap(2.4)),
            (0.65, 0.95, Opening::Awning(Mat::Purple)),
        ],
    }),
};
