//! St. Joseph Catholic Church, 830 Poplar Street: the brick basilica of 1889 to 1903 with its two spires and the
//! dome over the crossing, and the grounds round it on the block down to High Street.
//!
//! Places are the block's own: x runs along Mulberry Street and -z up 2nd Street. The front faces -z, to Poplar
//! Street, so that a visitor facing the altar has +x, the New Street side, on the left. Heights on the walls are
//! in metres above the church's floor, `F`.

mod glass;
mod grounds;
mod outside;
pub use crate::city::world::shapes;

use shapes::Ink;

use crate::city::{
    world::parcel::{Detail, Door, Evidence, Known, Parcel},
    *,
};

/// Its own brick, a dark wine red. The three photos of 2 September 2021 on Wikimedia Commons show it beside First Baptist in the same light,
/// with some three quarters of that church's red.
pub const BRICK: Ink = Ink::C(0xa66357);

pub static PARCEL: Parcel = Parcel {
    // Q074-0489 is still on the street front in `poplar_st_830`.
    numbers: &["Q074-0489"],
    address: "830 Poplar St",
    evidence: &[
        Evidence {
            what: "Plan of the walls, the axis, and the places of the towers, transepts and apse",
            known: Known::Measured,
            from: "OpenStreetMap, the county's aerial photo and lidar survey",
        },
        Evidence {
            what: "Heights of the eaves, ridges, spire tips, dome and floor",
            known: Known::Measured,
            from: "Lidar survey and the county's ground heights",
        },
        Evidence {
            what: "Plan of the steps, walks, parking lot, lane and trees",
            known: Known::Measured,
            from: "County aerial photo",
        },
        Evidence {
            what: "Facade, towers, spires, porch, windows, buttresses, turrets and dome, sized by eye",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, stjosephmacon.org, UNF Digital Commons and the NRHP form",
        },
        Evidence {
            what: "Colour of the brick",
            known: Known::Measured,
            from: "Sunlit walls in five photos of 26 July 2026 on Wikimedia Commons, and its shade beside First Baptist in three of 2 September 2021",
        },
        Evidence {
            what: "Nave, crossing, sanctuary, altars, organ loft, pews, statues and colours inside: what is there",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons and the NRHP form",
        },
        Evidence {
            what: "Every size and place inside: columns, vaults, loft, pews, altars, doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Subjects and drawing of the stained glass and statues",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places of the flying buttress turrets, chimneys and rounded bays at the rear",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places of the Holy Family statue, bell, marker, sign and lamps; heights of the curb and High Place walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which doors open: the four in the porch",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors of the rear wing, and how the areaway is bridged",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Trees and lots in the south half of the block",
            known: Known::Seen,
            from: "County aerial photo",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-358.0, 380.0),
    open_ground: false,

    doors,

    cellars: Vec::new,
    tops,

    contents: Scene::st_joseph,
    ground: Scene::st_joseph_ground,
};

/// The church's axis, its floor, and the floor of the areaway beside it.
const X: f32 = -358.1;
const F: f32 = 23.1;
const BASE: f32 = 19.0;

/// Where the porch begins, the front of the door wall, and its back.
const PORCH: f32 = 353.0;
const DOOR_WALL: f32 = 355.3;
const NAVE_FRONT: f32 = 355.7;

/// The doorways: their middles from the axis, and their widths.
const DOORWAYS: [(f32, f32); 3] = [(-3.7, 1.8), (0.0, 2.5), (3.7, 1.8)];

/// A stretch of the church's outer wall at its own floor: from, to, how thick, and its top above `F`.
type Stretch = ([f32; 2], [f32; 2], f32, f32);

/// The walls that shut the inside, going round from the front. Each is drawn and solid from this one list.
const WALLS: [Stretch; 23] = [
    // The tower faces that look into the nave, and on into the aisles.
    ([-362.9, 355.6], [-362.9, 359.4], 0.3, 15.4),
    ([-353.3, 355.6], [-353.3, 359.4], 0.3, 15.4),
    ([-364.2, 359.4], [-362.9, 359.4], 0.3, 15.4),
    ([-353.3, 359.4], [-352.0, 359.4], 0.3, 15.4),
    ([-368.6, 359.4], [-364.2, 359.4], 0.4, 8.4),
    ([-352.0, 359.4], [-347.6, 359.4], 0.4, 8.4),
    // The aisles.
    ([-368.6, 359.4], [-368.6, 375.3], 0.5, 8.4),
    ([-347.6, 359.4], [-347.6, 375.3], 0.5, 8.4),
    // The transept arms.
    ([-368.6, 375.3], [-371.3, 378.0], 0.5, 15.4),
    ([-371.3, 378.0], [-371.3, 385.5], 0.5, 15.4),
    ([-371.3, 385.5], [-368.6, 388.5], 0.5, 15.4),
    ([-368.6, 388.5], [-364.2, 388.5], 0.5, 15.4),
    ([-347.6, 375.3], [-344.8, 378.0], 0.5, 15.4),
    ([-344.8, 378.0], [-344.8, 385.5], 0.5, 15.4),
    ([-344.8, 385.5], [-347.6, 388.5], 0.5, 15.4),
    ([-347.6, 388.5], [-352.0, 388.5], 0.5, 15.4),
    // The sanctuary and the apse.
    ([-364.2, 388.5], [-364.2, 391.0], 0.5, 15.4),
    ([-364.1, 391.0], [-362.91, 394.53], 0.5, 15.4),
    ([-362.91, 394.53], [-359.84, 396.65], 0.5, 15.4),
    ([-359.84, 396.65], [-356.36, 396.65], 0.5, 15.4),
    ([-356.36, 396.65], [-353.29, 394.53], 0.5, 15.4),
    ([-353.29, 394.53], [-352.1, 391.0], 0.5, 15.4),
    ([-352.0, 391.0], [-352.0, 388.5], 0.5, 15.4),
];

/// A point well inside every stretch of `WALLS` near it.
fn inward([x, z]: [f32; 2], [u, w]: [f32; 2]) -> [f32; 2] {
    let (mx, mz) = ((x + u) / 2.0, (z + w) / 2.0);
    // The tower faces look away from their towers.
    if z < 359.5 && w < 359.5 {
        return [X, mz + if x == u { 0.0 } else { 5.0 }];
    }
    if mz > 388.6 && (-364.3..=-351.9).contains(&mx) {
        return [X, 390.0];
    }
    [X, mz.clamp(365.0, 383.0)]
}

fn rect([x0, x1]: [f32; 2], [z0, z1]: [f32; 2]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// The steps: the z where each flight or landing begins and ends, and the height there.
const STEPS: [([f32; 2], [f32; 2]); 4] = [
    ([338.5, 341.6], [18.5, 20.45]),
    ([341.6, 346.5], [20.45, 20.45]),
    ([346.5, 352.0], [20.45, F]),
    ([352.0, PORCH], [F, F]),
];
const STAIR_X: [f32; 2] = [-363.6, -352.6];

fn doors() -> Vec<Door> {
    let leaf = |id, label, x: f32, along: f32, width: f32| Door {
        id,
        label,
        hinge: Vec3::new(x, F, DOOR_WALL + 0.2),
        along: Vec2::new(along, 0.0),
        into: Vec2::Y,
        width,
        height: 2.7,
        mat: Mat::Pine,
        panes: 0,
        open: false,
    };
    vec![
        leaf("stj_front_left", "St. Joseph's front door", X + 1.25, -1.0, 1.25),
        leaf("stj_front_right", "St. Joseph's front door", X - 1.25, 1.0, 1.25),
        leaf("stj_side_left", "St. Joseph's side door", X + 4.6, -1.0, 1.8),
        leaf("stj_side_right", "St. Joseph's side door", X - 4.6, 1.0, 1.8),
    ]
}

/// The plan and the highest point of each part.
fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops = vec![
        (rect([-369.5, -362.9], [352.8, 359.4]), 69.6),
        (rect([-353.3, -346.7], [352.8, 359.4]), 69.5),
        (rect([-362.9, -353.3], [353.0, 355.6]), F + 9.5),
        (rect([-364.2, -352.0], [355.6, 391.0]), 44.0),
        (rect([-368.6, -364.2], [359.4, 375.5]), 32.8),
        (rect([-352.0, -347.6], [359.4, 375.5]), 32.8),
        (rect([-371.3, -344.7], [375.2, 388.5]), 44.0),
        (rect([-364.2, -352.0], [391.0, 397.0]), 44.0),
        (rect([-370.3, -346.0], [388.5, 398.7]), 31.5),
    ];
    tops.push((rect([X - 3.4, X + 3.4], [377.9, 384.7]), 55.0));
    tops
}
