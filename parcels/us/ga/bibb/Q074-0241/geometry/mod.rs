//! 1058 Georgia Avenue: two blocks of flats of 1966 with flat roofs in steps down the slope, and a car park between them.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. None of it
//! can be walked into. Sources are in `notes/georgia-avenue.md` in the research cache.

use std::borrow::Cow;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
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
    numbers: &["Q074-0241"],
    address: "1058 Georgia Avenue",
    evidence: &[
        Evidence {
            what: "Outlines, steps and heights of the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roofs with their machines, car park and lines",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Walls, windows and doors: no photo was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no plan was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-751.4, 159.6)],
    ..Parcel::EMPTY
};

const P0: [[f32; 2]; 4] = [
    [-723.89, 195.26],
    [-734.65, 201.44],
    [-741.85, 188.91],
    [-731.09, 182.73],
];
const P1: [[f32; 2]; 4] = [
    [-716.96, 207.34],
    [-727.72, 213.52],
    [-734.65, 201.44],
    [-723.89, 195.26],
];
const P2: [[f32; 2]; 4] = [[-748.08, 153.56], [-758.62, 159.62], [-765.7, 147.3], [-755.15, 141.25]];
const P3: [[f32; 2]; 4] = [
    [-741.49, 165.03],
    [-752.04, 171.09],
    [-758.62, 159.62],
    [-748.08, 153.56],
];

static BLOCKS: [Block; 4] = [
    Block {
        plan: Cow::Borrowed(&P0),
        foot: 26.0,
        top: 35.01,
        wall: C(0xa0644c),
        look: Look::Rows(Rows {
            first: 2.0,
            storey: 2.75,
            wide: 1.8,
            high: 1.3,
            every: 3.4,
            frame: M(Mat::Trim),
            ledge: None,
        }),
    },
    Block {
        plan: Cow::Borrowed(&P1),
        foot: 26.0,
        top: 32.41,
        wall: C(0xa0644c),
        look: Look::Rows(Rows {
            first: 2.0,
            storey: 2.75,
            wide: 1.8,
            high: 1.3,
            every: 3.4,
            frame: M(Mat::Trim),
            ledge: None,
        }),
    },
    Block {
        plan: Cow::Borrowed(&P2),
        foot: 26.0,
        top: 39.31,
        wall: C(0xa0644c),
        look: Look::Rows(Rows {
            first: 2.0,
            storey: 2.75,
            wide: 1.8,
            high: 1.3,
            every: 3.4,
            frame: M(Mat::Trim),
            ledge: None,
        }),
    },
    Block {
        plan: Cow::Borrowed(&P3),
        foot: 26.0,
        top: 37.31,
        wall: C(0xa0644c),
        look: Look::Rows(Rows {
            first: 2.0,
            storey: 2.75,
            wide: 1.8,
            high: 1.3,
            every: 3.4,
            frame: M(Mat::Trim),
            ledge: None,
        }),
    },
];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 4] = [
    ([-732.5, 193.0], [1.8, 1.1, 1.4], 35.01),
    ([-727.5, 204.5], [1.8, 1.1, 1.4], 32.41),
    ([-753.0, 152.0], [1.8, 1.1, 1.4], 39.31),
    ([-749.0, 163.0], [1.8, 1.1, 1.4], 37.31),
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-733.01, 191.65),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0x8b8b87));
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
    at: [-735.0, 185.0, 0.0],
    floor: 30.31,
    lumps: &[],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[[-0.99, 21.63], [-17.55, 12.12], [-8.89, -2.97], [7.68, 6.54]],
        )],
        paths: &[
            (Mat::WhitePaint, &[[0.76, 8.33], [3.11, 4.26]], 0.1),
            (Mat::WhitePaint, &[[-1.58, 6.99], [0.76, 2.91]], 0.1),
            (Mat::WhitePaint, &[[-3.92, 5.65], [-1.58, 1.57]], 0.1),
            (Mat::WhitePaint, &[[-6.26, 4.3], [-3.92, 0.23]], 0.1),
            (Mat::WhitePaint, &[[-8.6, 2.96], [-6.26, -1.12]], 0.1),
            (Mat::WhitePaint, &[[-10.94, 1.61], [-8.6, -2.46]], 0.1),
        ],
        trees: &[
            [-717.4, 220.0, 4.5, 17.2],
            [-722.5, 220.0, 4.0, 14.7],
            [-721.5, 214.0, 2.5, 13.3],
            [-750.5, 139.5, 3.0, 12.2],
            [-740.0, 156.5, 3.0, 11.9],
            [-748.5, 144.0, 3.0, 9.5],
            [-731.0, 213.0, 1.5, 9.3],
            [-709.0, 207.5, 2.5, 6.8],
            [-722.0, 187.0, 1.5, 4.9],
            [-724.5, 183.0, 2.5, 4.1],
            [-717.0, 195.5, 1.5, 4.4],
        ],
        lot: &[
            [-704.25, 214.21],
            [-756.37, 125.93],
            [-773.55, 138.69],
            [-724.62, 226.14],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
