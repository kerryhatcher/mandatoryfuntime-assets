//! Fire Station No. 9, 2303 Shurling Drive. Modelled as a plain box on the building the map has on the site, from the outline and
//! height in `data/map`. Its doors, windows and roof are not modelled yet.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "2303 Shurling Dr",
    evidence: &[
        Evidence {
            what: "Outline of the walls",
            known: Known::Measured,
            from: "OpenStreetMap building, as in data/map (ODbL 1.0)",
        },
        Evidence {
            what: "Height of the walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Brick colour",
            known: Known::Seen,
            from: "georgiafiredept.blogspot.com, c. 2010",
        },
        Evidence {
            what: "Roof: drawn flat, not as the hipped or gabled roof in the photo",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Doors, bay openings and windows",
            known: Known::Guess,
            from: "",
        },
    ],
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

const OUTLINE: &[[f32; 2]] = &[
    [1605.3, -4902.9],
    [1604.1, -4904.4],
    [1599.6, -4901.1],
    [1592.7, -4910.3],
    [1597.0, -4913.4],
    [1595.2, -4915.8],
    [1614.8, -4930.4],
    [1621.9, -4920.9],
    [1617.5, -4917.6],
    [1620.2, -4914.0],
];

/// Photo from georgiafiredept.blogspot.com, c. 2010: tan brick, two white bay doors, flat-roofed bay block. Brick colour from the c. 2010 photo.
static BUILDING: Building<'static> = Building {
    outline: OUTLINE,
    height: 3.4,
    storeys: 1,
    start: 0.0,
    wall: Mat::TanBrick,
    front: None,
};
