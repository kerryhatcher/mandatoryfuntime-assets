//! 1365 Linden Avenue: the row of shops of Mercer Village on the plaza, one storey high, where Linden Avenue ends at Coleman Avenue.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. None of it
//! can be walked into. Sources are in `notes/linden-avenue.md` in the research cache.

use std::borrow::Cow;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    Mat, Scene,
    world::{
        campus::{self, Block, Look, Rows},
        home::*,
        kit::Model,
        parcel::*,
    },
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0036"],
    address: "1365 Linden Avenue",
    evidence: &[
        Evidence {
            what: "Outline, heights of the roofs, parapets, corner tower and bay, machines on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White roof behind parapets of red brick",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Walls, windows and doors: no photo of them was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

const BRICK: Ink = C(0x8d5a48);
const TAN: Ink = C(0xc9bda6);

const P0: [[f32; 2]; 4] = [
    [-1387.4, 1587.6],
    [-1369.4, 1587.6],
    [-1369.4, 1603.1],
    [-1387.4, 1603.1],
];
const P1: [[f32; 2]; 4] = [
    [-1387.3, 1603.1],
    [-1369.6, 1603.1],
    [-1369.6, 1631.4],
    [-1387.3, 1631.4],
];
const P2: [[f32; 2]; 4] = [
    [-1398.0, 1588.0],
    [-1387.4, 1588.0],
    [-1387.4, 1618.3],
    [-1398.0, 1618.3],
];
const P3: [[f32; 2]; 4] = [
    [-1389.9, 1622.2],
    [-1387.3, 1622.2],
    [-1387.3, 1627.2],
    [-1389.9, 1627.2],
];

/// Shop windows, one row.
const SHOP: Look = Look::Rows(Rows {
    first: 0.55,
    storey: 9.0,
    wide: 2.3,
    high: 2.3,
    every: 3.1,
    frame: M(Mat::Charcoal),
    ledge: None,
});

static BLOCKS: [Block; 4] = [
    Block {
        plan: Cow::Borrowed(&P0),
        foot: 35.1,
        top: 40.13,
        wall: BRICK,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P1),
        foot: 35.1,
        top: 39.0,
        wall: BRICK,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P2),
        foot: 35.0,
        top: 39.6,
        wall: TAN,
        look: Look::Blank,
    },
    Block {
        plan: Cow::Borrowed(&P3),
        foot: 35.0,
        top: 38.9,
        wall: TAN,
        look: Look::Blank,
    },
];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 4] = [
    ([-1377.0, 1600.3], [1.8, 1.1, 1.4], 40.13),
    ([-1389.0, 1615.0], [1.6, 1.0, 1.3], 39.6),
    ([-1379.0, 1612.0], [1.8, 1.1, 1.4], 39.0),
    ([-1379.0, 1624.0], [1.8, 1.1, 1.4], 39.0),
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-1378.0, 1595.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xdedcd4));
        machines(s);
        HOME.draw(s, &Model::default());
    },
    ground: |s, tile| HOME.ground(s, tile),
};

fn machines(s: &mut Scene) {
    for (p, size, roof) in MACHINES {
        block(
            s,
            C(0x9a9d9e),
            Vec3::new(p[0], roof + size[1] / 2.0 - 0.02, p[1]),
            Vec3::X,
            size.into(),
        );
        drum(
            s,
            M(Mat::Charcoal),
            p,
            (roof + size[1] - 0.02, size[2] * 0.3),
            (roof + size[1] + 0.03, size[2] * 0.3),
            10,
            0.0,
        );
    }
}

/// What stands on the walls and the ground round it.
pub static HOME: Home = Home {
    at: [-1398.0, 1632.0, 0.0],
    floor: 35.46,
    lumps: &[
        ([10.6, 44.15, 27.8, 44.5], 4.54, 5.64, C(0x8d5a48)),
        ([28.25, 28.9, 28.6, 43.2], 4.54, 5.54, C(0x8d5a48)),
        ([28.05, 19.0, 28.4, 28.8], 3.44, 5.54, C(0x8d5a48)),
        ([27.4, 13.0, 28.45, 19.0], 3.44, 6.54, C(0x8d5a48)),
        ([28.05, 0.6, 28.4, 13.0], 3.44, 5.54, C(0x8d5a48)),
        ([27.8, 43.2, 29.4, 44.6], -0.46, 6.64, C(0x7d4b3b)),
    ],
    yard: Yard {
        paved: &[],
        paths: &[(Mat::Concrete, &[[29.6, 43.4], [29.6, 0.6]], 1.8)],
        lot: &[
            [-1370.11, 1588.38],
            [-1387.37, 1588.56],
            [-1386.98, 1631.7],
            [-1369.72, 1631.61],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
