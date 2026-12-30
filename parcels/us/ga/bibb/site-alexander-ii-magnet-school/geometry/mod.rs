//! Alexander II Magnet School, 1156 College Street: a brick schoolhouse of 1901-02 with a deep entrance under its
//! cornice, and the two long wings, hall and gymnasium that were built round it a century later.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The front faces `-x`. The inside of the old school is made up, as it is a working school with no published plan, and
//! the newer parts are left shut. Sources are in `docs/research/alexander-ii-magnet-school.md`.

mod grounds;
mod inside;
mod old;

mod wings;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::Model,
            outdoors::{self, rect, roof},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "1156 College Street",
    evidence: &[
        Evidence {
            what: "Outline, ridges, eaves and flat roofs of the old school, both wings, the hall and the gymnasium",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front of the old school: windows, piers, entrance recess with its steps, arch and doors, letters and tablets",
            known: Known::Seen,
            from: "Photo by a Wikimedia Commons contributor (CC BY-SA 4.0), and a photo on visitmacon.org",
        },
        Evidence {
            what: "Heights of the front's windows, sills and cornice",
            known: Known::Seen,
            from: "Scaled on the square-on photo, whose width is measured, to about 0.2 m",
        },
        Evidence {
            what: "West end of the north wing: brick with pale bands, green windows and a small green canopy",
            known: Known::Seen,
            from: "Edge of the photo on Wikimedia Commons",
        },
        Evidence {
            what: "Forecourt, covered walk, car park, courts, playgrounds with their shade sails",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Sides and back of the old school, and all other walls of the new parts: how many windows and doors, and where",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the covered walk, the sails and the climbing frames",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All of the inside of the old school: rooms, stairs, doors and furniture. It is an invention, and not the real plan",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The wings, hall and gymnasium are left shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-945.0, 1356.0),
    open_ground: false,

    cellars: Vec::new,
    doors: inside::doors,

    tops: || {
        MASSES
            .iter()
            .map(|m| (rect(m.0), m.2))
            .chain([(rect(RECESS), EAVES)])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        old::draw(s);

        wings::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const BRICK: Ink = M(Mat::RedBrick);
/// The newer brick of the wings.
const NEW_BRICK: Ink = C(0x9c4f3f);
const STONE: Ink = C(0xc9c4b6);
const GREEN: Ink = C(0x1f3f38);
const CREAM: Ink = C(0xcdbb9b);
const TIN: Mat = Mat::PaintGrey;
const PIPE: Ink = C(0x6f625a);

const FRONT: f32 = -982.3;
/// The middle of the front.
const MIDDLE: f32 = 1355.2;
const EAVES: f32 = 42.4;
const RIDGE: f32 = 44.7;
/// The floor inside the front door.
const FLOOR: f32 = 33.4;
/// The deep entrance, under the roof.
const RECESS: [f32; 4] = [FRONT, 1351.95, -979.2, 1358.45];

const NORTH_FRONT: [f32; 4] = [FRONT, 1343.4, -969.4, 1351.95];
const SOUTH_FRONT: [f32; 4] = [FRONT, 1358.45, -969.4, 1367.0];
const NORTH_BACK: [f32; 4] = [-969.4, 1342.2, -956.8, 1351.1];
const SOUTH_BACK: [f32; 4] = [-969.4, 1360.4, -956.8, 1369.3];
const CENTRE: [f32; 4] = [-979.2, 1351.95, -966.0, 1358.45];
const REAR: [f32; 4] = [-969.4, 1351.1, -957.7, 1360.4];
const LINK: [f32; 4] = [-957.7, 1352.0, -953.5, 1358.7];
const BUMP: [f32; 4] = [-953.8, 1345.5, -951.0, 1364.9];
const CONNECTOR: [f32; 4] = [-951.0, 1335.0, -938.8, 1375.0];
const HALL: [f32; 4] = [-938.8, 1345.0, -925.5, 1366.6];
const GYM: [f32; 4] = [-925.7, 1340.6, -907.2, 1368.9];
const NORTH_WING: [f32; 4] = [-973.6, 1315.9, -929.5, 1334.3];
const SOUTH_WING: [f32; 4] = [-973.6, 1375.8, -928.0, 1394.2];
/// The bays under the cross gables of the wings: outside, then in the middle, of each.
const BAYS: [[f32; 4]; 4] = [
    [-951.0, 1314.2, -938.8, 1315.9],
    [-951.0, 1334.3, -938.8, 1336.3],
    [-951.0, 1374.2, -938.8, 1375.8],
    [-951.0, 1394.2, -938.8, 1396.5],
];
const NORTH_ROOM: [f32; 4] = [-939.3, 1310.4, -929.5, 1315.9];
const SHED: [f32; 4] = [-964.9, 1311.0, -950.4, 1313.7];

/// Each part that stands on the ground, with its foot and its highest point.
static MASSES: [([f32; 4], f32, f32); 18] = [
    (NORTH_FRONT, 27.0, RIDGE),
    (SOUTH_FRONT, 27.0, RIDGE),
    (NORTH_BACK, 27.0, RIDGE),
    (SOUTH_BACK, 27.0, RIDGE),
    (CENTRE, 27.0, RIDGE),
    (REAR, 27.0, 41.0),
    (LINK, 27.0, 40.2),
    (BUMP, 27.0, 39.8),
    (CONNECTOR, 27.0, 39.9),
    (HALL, 27.0, 38.1),
    (GYM, 27.0, 37.0),
    (NORTH_WING, 27.0, 42.5),
    (SOUTH_WING, 27.0, 42.5),
    (BAYS[0], 27.0, 41.9),
    (BAYS[1], 27.0, 41.9),
    (BAYS[2], 27.0, 41.9),
    (BAYS[3], 27.0, 41.9),
    (NORTH_ROOM, 27.0, 36.1),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    old::build(&mut m);

    grounds::build(&mut m);
    m
});

/// The four slopes and the flat top of a wing's roof, from its eaves to its deck.
const WING_EAVES: f32 = 40.4;
const WING_DECK: f32 = 42.5;

/// A sash window in a green frame with small panes, under a flat arch of bricks and over a stone sill.
fn window(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], wide: f32, (across, up): (usize, usize)) {
    let h = wide / 2.0;
    slab(s, GREEN, f, [u - h, u + h], [low, high], [0.0, 0.05]);
    let (a, b, c, d) = (u - h + 0.08, u + h - 0.08, low + 0.08, high - 0.08);
    let glass = if s.random() < 0.3 { C(0x9fa79a) } else { PANE };
    panel(s, glass, f, [a, b], [c, d], 0.06);
    slab(
        s,
        GREEN,
        f,
        [a, b],
        [(c + d) / 2.0 - 0.035, (c + d) / 2.0 + 0.035],
        [0.06, 0.09],
    );
    for i in 1..across {
        let x = a + (b - a) * i as f32 / across as f32;
        slab(s, GREEN, f, [x - 0.012, x + 0.012], [c, d], [0.06, 0.075]);
    }
    for i in (1..up).filter(|i| i * 2 != up) {
        let y = c + (d - c) * i as f32 / up as f32;
        slab(s, GREEN, f, [a, b], [y - 0.012, y + 0.012], [0.06, 0.075]);
    }
}
