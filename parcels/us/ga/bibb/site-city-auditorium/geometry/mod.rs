//! The City Auditorium, 415 First Street: Egerton Swartwout's hall of 1925, with Doric colonnades on three
//! sides, inscriptions in the frieze, a blank back wall and a wide, shallow copper dome.
//!
//! Places are block coordinates. Heights are above the main floor and terraces, `F`, which is flush with
//! Cherry Street Lane on the south and stands above Cherry and First Streets. Inside, `hall` has what one walks on and bumps into
//! and `look` how it looks. The research, with what is known and what is not, is in `notes/city-auditorium.md` in the research cache.

mod building;
mod doors;
mod hall;
mod parts;
mod site;

use crate::city::{
    world::parcel::{Detail, Door, Evidence, Known, Parcel, Wall},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "415 First St",
    evidence: &[
        Evidence {
            what: "Outline with its four notched corners",
            known: Known::Seen,
            from: "OpenStreetMap way 170561244, which agrees with the county's aerial photo",
        },
        Evidence {
            what: "Heights of the parapet, roof and dome, and the dome's curve",
            known: Known::Measured,
            from: "Lidar survey",
        },
        Evidence {
            what: "Places of the roof vents and units",
            known: Known::Measured,
            from: "The county aerial photo of 2025, moved by how far it leans there, which the lidar tells",
        },
        Evidence {
            what: "Width of the dome, place of the chimney, and the south colonnade's spacing",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 0.1 m a pixel",
        },
        Evidence {
            what: "Plan of the north terrace, the north and northeast stairs and the lane's kerb",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo and ground grid",
        },
        Evidence {
            what: "Columns, their number on each face, entablature, railings and lanterns",
            known: Known::Seen,
            from: "NRHP 71000262 photos of 1971 and the 1960s, Wikimedia Commons, visitmacon.org",
        },
        Evidence {
            what: "Ground storey doors, upper arches and niches, colours and materials",
            known: Known::Seen,
            from: "The same photos and hmdb.org marker 186810",
        },
        Evidence {
            what: "Words MANUFACTURING, SCIENCE, COMMERCE, LITERATURE, AGRICULTURE and TRANSPORTATION in the frieze, and the plaque",
            known: Known::Seen,
            from: "NRHP, hmdb.org and visitmacon.org photos",
        },
        Evidence {
            what: "Front steps, stair piers and boxwoods on First Street",
            known: Known::Seen,
            from: "NRHP 1971 photo, Wikimedia Commons 2007 and the aerial",
        },
        Evidence {
            what: "Basement arches with fan grilles and brick trim on Cherry Street, and the northeast stair",
            known: Known::Seen,
            from: "hmdb.org photo, a 1960s NRHP photo and Smallwood's rendering",
        },
        Evidence {
            what: "Street-level pavement at the northeast corner, cut below the county's ground grid, which carries the terrace's height out over it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Depth of the colonnade, 3.8 m from the edge to the wall",
            known: Known::Measured,
            from: "Measured drawings in the county's bid documents, which give about 0.8 m more: the stairs behind it need that here",
        },
        Evidence {
            what: "Spacing of the coffered ceiling behind the columns",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plan inside: the round hall, its doors and columns, the edge of the balcony, the stage, the lobbies, the four stairs, the Green Room and the lobby below",
            known: Known::Measured,
            from: "Plans in the county's bid documents, sizes only",
        },
        Evidence {
            what: "Look of the hall: arches, balcony with its festoons, cove, black steel dome with its ribs and lamps, columns and painting at the stage, black drapes",
            known: Known::Seen,
            from: "Photos by the county's newsroom, the Macon Centreplex and visitors, 2012 to 2023",
        },
        Evidence {
            what: "Lobbies: cream walls, cross vaults, lanterns, terrazzo with strips of marble, the sign to the balcony",
            known: Known::Seen,
            from: "Photos of the county's newsroom, 2020, and of visitors, 2014",
        },
        Evidence {
            what: "Green Room: green mouldings, a patterned border, black drapes, green carpet",
            known: Known::Seen,
            from: "Photos of the county's newsroom, June 2022",
        },
        Evidence {
            what: "Heights inside: the balcony's rows, the stage, the ceilings and the lobby below",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which doors open, the painting's figures (its subject is known), the number of seats, the chairs on the floor and the Green Room's furniture",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Offices, ticket booths, toilets and dressing rooms are shut",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of arches, doors and steps: scaled by eye from photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places of the basement arches and the door under the north stair, and which way its flights fall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which upper arches on the south face are blind (all are drawn blind)",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The two columns at the ends of the west face, and the back wall's extent between them",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Wreaths without words elsewhere in the frieze: there may be more words",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No doors in the northwest and southwest corners",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Lamp posts, which are partly from 1960s photos, and the shrubs, bare trees and cooling yard",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-201.0, 202.0),
    open_ground: false,

    doors: doors::doors,

    cellars: || site::cellars().into_iter().chain(hall::dug()).collect(),
    tops,

    contents: Scene::auditorium,
    ground: Scene::auditorium_ground,
};

/// The main floor and the terraces.
const F: f32 = 5.0;

/// The walls of the ground storey, from OpenStreetMap, with the back wall's edge split where the columns at
/// its ends stand clear of it.
const PLAN: [[f32; 2]; 18] = [
    [-181.65, 229.13],
    [-220.27, 229.04],
    [-220.28, 224.95],
    [-223.25, 221.92],
    [-227.61, 221.91],
    [-227.6, 219.15],
    [-227.6, 186.3],
    [-227.58, 183.46],
    [-223.21, 183.5],
    [-220.49, 180.84],
    [-220.5, 176.38],
    [-181.89, 176.48],
    [-181.9, 180.65],
    [-179.11, 183.5],
    [-174.83, 183.5],
    [-174.88, 221.95],
    [-178.8, 221.95],
    [-181.66, 224.75],
];
/// The edge of `PLAN` that is the blank back wall.
const BACK_EDGE: usize = 5;
/// The faces that have a colonnade and a row of arches.
const SOUTH_EDGE: usize = 0;
const NORTH_EDGE: usize = 10;
const EAST_EDGE: usize = 14;

/// The wall behind the columns. Its west side is the back wall.
const UPPER: [[f32; 2]; 16] = [
    [-217.9, 179.25],
    [-184.65, 179.25],
    [-184.65, 181.85],
    [-180.2, 186.3],
    [-177.65, 186.3],
    [-177.65, 219.15],
    [-179.96, 219.15],
    [-184.45, 223.64],
    [-184.45, 226.33],
    [-217.9, 226.33],
    [-217.9, 223.64],
    [-222.4, 219.15],
    [-227.6, 219.15],
    [-227.6, 186.3],
    [-222.4, 186.3],
    [-217.9, 181.85],
];

/// The first column of the north and south faces, of the east face, and the spacing of all of them.
const COLUMN_X: f32 = -219.8;
const COLUMN_Z: f32 = 183.9;
const BAY: f32 = 4.185;

/// Where every column stands.
fn columns() -> Vec<Vec2> {
    let mut all = Vec::new();
    for i in 0..10 {
        let along = BAY * i as f32;
        all.extend([
            vec2(COLUMN_X + along, 177.1),
            vec2(COLUMN_X + along, 228.4),
            vec2(-175.6, COLUMN_Z + along),
        ]);
    }
    // Two at each corner, and one at each end of the back wall.
    all.extend([
        vec2(-182.2, 181.2),
        vec2(-179.6, 183.9),
        vec2(-179.6, 221.6),
        vec2(-182.2, 224.3),
        vec2(-219.8, 224.3),
        vec2(-222.5, 221.6),
        vec2(-219.8, 181.2),
        vec2(-222.5, 183.9),
        vec2(-226.9, 183.9),
        vec2(-226.9, 221.6),
    ]);
    all
}

fn square(at: Vec2, size: f32) -> Vec<[f32; 2]> {
    boxed([
        at.x - size / 2.0,
        at.y - size / 2.0,
        at.x + size / 2.0,
        at.y + size / 2.0,
    ])
}

/// The outline of a box, from its lowest and highest x and z.
fn boxed([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(PLAN.to_vec(), F + 15.4), (square(building::DOME, 28.0), F + 22.6)]
}

impl Scene {
    fn auditorium(&mut self) {
        self.go_to([-201.0, 202.0]);
        self.auditorium_building(true);
        self.auditorium_site(true);
    }
}
