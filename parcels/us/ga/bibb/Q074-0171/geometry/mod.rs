//! First Presbyterian Church, 682 Mulberry Street: the stucco sanctuary of 1858 with its tower and spire, the
//! wings behind it, the courtyard finished in 2025, and the sanctuary inside. The fellowship hall is a building
//! of its own on the map, and has a folder of its own.
//!
//! Places are on the map, in metres: x along Mulberry Street and z towards the lane behind. Heights are above
//! the ground in front of the great door.

pub mod draw;
mod entrance;
mod grounds;
mod sanctuary;
mod tower;
mod wings;

use crate::city::{world::parcel::*, *};
use draw::*;

/// The floor of the sanctuary, 8 ft up, over the raised basement.
const FLOOR: f32 = 2.44;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0171"],
    address: "682 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan of the sanctuary, tower and wings; eaves and ridges; place of the tower and chimney",
            known: Known::Measured,
            from: "USGS lidar, the county's aerial photo and OpenStreetMap way 170561274",
        },
        Evidence {
            what: "Height of the finial (183 ft) and of the main floor (8 ft)",
            known: Known::Measured,
            from: "National Register nomination 72000364, 1972",
        },
        Evidence {
            what: "Corner turrets, corbel friezes, five side windows, blind niches, scissor trusses",
            known: Known::Seen,
            from: "National Register nomination 72000364 and photos on fpcmacon.org, hmdb.org and Wikimedia Commons",
        },
        Evidence {
            what: "Heights of the tower's stages and the sizes of its openings",
            known: Known::Seen,
            from: "A long-lens photo from the west (Wikimedia Commons, 2011) scaled to the lidar heights, about 0.7 m either way",
        },
        Evidence {
            what: "Stucco and roof colours, dormers, east side, courtyard turf, front fence, gates and lamps",
            known: Known::Seen,
            from: "Photos on fpcmacon.org, 2025",
        },
        Evidence {
            what: "1st Street side: awning, the school's gable with its rosette and crosses, and the wall there",
            known: Known::Seen,
            from: "Photo of the west side, 2025",
        },
        Evidence {
            what: "Door, fanlight, front steps and the wall with the sign",
            known: Known::Seen,
            from: "Photos on fpcmacon.org and hmdb.org, and the church architect's renderings",
        },
        Evidence {
            what: "Historic marker, name sign and National Register plaque: looks",
            known: Known::Seen,
            from: "hmdb.org marker 44944 and a photo of the sign",
        },
        Evidence {
            what: "The sanctuary inside: pews, runner, stained glass colours, ceiling, coves, organ and pulpit",
            known: Known::Seen,
            from: "Photos on fpcmacon.org, byfaithonline.com and Macon news sites",
        },
        Evidence {
            what: "Where each thing stands inside, the heights of the coves, trusses and gallery, and the vestibule",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The pictures in the stained glass, and the glass in the ceiling: only their colours are from photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Exact shape of the front steps, their rails and the piers",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colonnade and its portal: only architect's renderings were found, so they may not be as built",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Courtyard planting, benches, speaker box and where each lamp stands",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "West side of the sanctuary (taken to mirror the east), the areaway's depth, and its bench",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "South and east sides of the rear addition, most windows on the wings, and the porch's far arches",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Where the marker, notice board, trees and shrubs stand",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sanctuary's heights are set 1 m lower than the lidar's figures, which are above the ground beside each wall and not above the front step",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-116.0, 15.0),
    open_ground: false,

    doors,

    cellars: Vec::new,
    tops,

    contents: Scene::fpc_church,
    ground: Scene::fpc_paving,
};

/// The height of the ground at a place, above the datum.
fn ground_at(x: f32, z: f32) -> f32 {
    map::ground(Vec2::new(x, z)) - datum()
}

/// The two leaves of the great door.
fn doors() -> Vec<Door> {
    use entrance::*;
    let leaf = |id, label, x: f32, along: Vec2| Door {
        id,
        label,
        hinge: at(x, FLOOR, DOOR_Z),
        along,
        into: Vec2::Y,
        width: DOOR_WIDE / 2.0,
        height: DOOR_TOP - FLOOR,
        mat: Mat::Maroon,
        panes: 0,
        open: false,
    };
    vec![
        leaf(
            "fpc_front_west",
            "First Presbyterian's west front door",
            DOOR_X - DOOR_WIDE / 2.0,
            Vec2::X,
        ),
        leaf(
            "fpc_front_east",
            "First Presbyterian's east front door",
            DOOR_X + DOOR_WIDE / 2.0,
            Vec2::NEG_X,
        ),
    ]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let base = datum();
    let part = |rect, height: f32| (plan(rect), base + height);
    let [cx, cz] = tower::CENTRE;
    vec![
        part(
            [sanctuary::WEST, sanctuary::EAST, sanctuary::NORTH, sanctuary::SOUTH],
            sanctuary::RIDGE,
        ),
        part([tower::X0, tower::X1, tower::Z0, tower::Z1], 24.1),
        part([cx - 2.9, cx + 2.9, cz - 2.9, cz + 2.9], 36.7),
        part([cx - 0.5, cx + 0.5, cz - 0.5, cz + 0.5], tower::TOP),
        part(wings::REAR, 12.5),
        part(wings::SCHOOL, 8.6),
        part(wings::SCHOOL_SOUTH, 4.5),
        part(wings::PORCH, 4.7),
    ]
}

impl Scene {
    fn fpc_church(&mut self) {
        self.go_to([-116.0, 15.0]);
        self.fpc_sanctuary_shell();
        self.fpc_tower_shell();
        self.fpc_entrance_shell();
        self.fpc_wings_shell();
        self.fpc_sanctuary_details();
        self.fpc_tower_details();
        self.fpc_entrance_details();
        self.fpc_wings_details();

        self.fpc_grounds();
    }
}
