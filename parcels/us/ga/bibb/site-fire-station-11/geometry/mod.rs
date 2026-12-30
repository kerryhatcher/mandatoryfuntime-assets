//! Fire Station No. 11, 3020 Riverside Drive. Modelled as a plain box on the building the map has on the site, from the outline and
//! height in `data/map`. Its doors, windows and roof are not modelled yet.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "3020 Riverside Dr",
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
    [-6734.7, -1961.3],
    [-6703.1, -1949.2],
    [-6707.1, -1939.0],
    [-6715.9, -1942.3],
    [-6718.2, -1936.5],
    [-6734.9, -1942.9],
    [-6733.1, -1947.6],
    [-6739.1, -1949.9],
];

/// Photo from georgiafiredept.blogspot.com, c. 2010: brick with white fascia. Brick colour from the c. 2010 photo.
static BUILDING: Building<'static> = Building {
    outline: OUTLINE,
    height: 3.1,
    storeys: 1,
    start: 0.0,
    wall: Mat::RedBrick,
    front: None,
};
