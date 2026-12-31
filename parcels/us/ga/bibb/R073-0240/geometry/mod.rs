//! J. Reid's Tavern.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0240"],
    address: "317 Cotton Ave",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Terracotta paint with tall, narrow windows, over plain brick.
static BUILDING: Building<'static> = Building {
    outline: TAVERN,
    height: 15.3,
    storeys: 3,
    start: 0.0,
    wall: Mat::TanBrick,
    front: Some(Front {
        faces: faces_plaza,

        mat: Mat::Terracotta,
        base: Mat::TanBrick,
        trim: Mat::Cream,
        sign: "COTTON CORNER KITCHEN",
        upper: Upper::Boarded(&[(0.15, 0.8), (0.38, 2.5), (0.63, 0.8), (0.89, 0.8)], 2.9),
        parapet: &[],
        crown: Crown::Line,
        street: &[(0.18, 0.50, Opening::Window), (0.53, 0.64, Opening::Door)],
    }),
};
