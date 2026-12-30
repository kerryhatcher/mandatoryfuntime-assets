//! The corner building: The Mule Barn on the plaza, and Lawrence Mayer Florist on Mulberry Street.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0241"],
    address: "610 Mulberry St",
    buildings: &[&BUILDING],
    extras: Some(extras),
    ..Parcel::EMPTY
};

/// The florist's shopfront on Mulberry Street, at the corner.
static FLORIST: Front<'static> = Front {
    faces: faces_plaza,

    mat: Mat::Cream,
    base: Mat::Navy,
    trim: Mat::Navy,
    sign: "PETAL WAGON ON MULBERRY",
    upper: Upper::Bays(0),
    parapet: &[],
    crown: Crown::Line,
    street: &[
        (0.03, 0.33, Opening::Awning(Mat::DarkCloth)),
        (0.42, 0.56, Opening::Door),
        (0.65, 0.97, Opening::Awning(Mat::DarkCloth)),
    ],
};

/// The rounded end of the corner building, between its two fronts.
pub(in crate::city) static CORNER_END: Front<'static> = Front {
    faces: faces_plaza,
    mat: Mat::Cream,
    base: Mat::Navy,
    trim: Mat::Navy,
    sign: "",
    upper: Upper::Bays(0),
    parapet: &[],
    crown: Crown::Line,
    street: &[(0.08, 0.92, Opening::Window)],
};

/// The corner: the florist on Mulberry Street and The Mule Barn on the plaza.
static BUILDING: Building<'static> = Building {
    outline: CORNER,
    height: 13.1,
    storeys: 3,
    start: 0.0,
    wall: Mat::Cream,
    front: Some(Front {
        faces: faces_plaza,

        mat: Mat::Cream,
        base: Mat::Navy,
        trim: Mat::Navy,
        sign: "THE LANTERN STABLE",
        upper: Upper::Bays(5),
        parapet: &[],
        crown: Crown::Line,
        street: &[
            (0.03, 0.17, Opening::Window),
            (0.19, 0.33, Opening::Window),
            (0.35, 0.43, Opening::Door),
            (0.45, 0.60, Opening::Window),
            (0.62, 0.77, Opening::Window),
            (0.79, 0.87, Opening::Door),
            (0.89, 0.98, Opening::Window),
        ],
    }),
};

/// The florist's shopfront, on the Mulberry Street side.
fn extras(scene: &mut Scene) {
    let out = Vec3::NEG_Z;
    scene.floor = map::ground(Vec2::new(-6.0, -4.0));
    scene.street_level(&FLORIST, Vec3::new(-6.0, 0.0, -3.1), Vec3::Y.cross(out), out, 17.0);
}
