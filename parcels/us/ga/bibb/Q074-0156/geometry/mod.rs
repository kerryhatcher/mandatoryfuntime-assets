//! 228 Spring Street: a large low building of 1972 under white flat roofs, with a car park beside it.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. None of it
//! can be walked into. Sources are in `notes/walnut-street.md` in the research cache.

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
    numbers: &["Q074-0156"],
    address: "228 Spring Street",
    evidence: &[
        Evidence {
            what: "Outline, heights of the roofs, machines on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, windows and doors: no photo of them was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "White roofs, machines, car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The inside is left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

const TAN: Ink = C(0xc9bda6);

const P0: [[f32; 2]; 4] = [[-489.8, -176.0], [-469.4, -176.0], [-469.4, -152.6], [-489.8, -152.6]];
const P1: [[f32; 2]; 4] = [[-469.4, -176.6], [-450.3, -176.6], [-450.3, -153.4], [-469.4, -153.4]];
const P2: [[f32; 2]; 4] = [[-489.3, -152.6], [-468.9, -152.6], [-468.9, -127.7], [-489.3, -127.7]];

/// Shop windows, one row.
const SHOP: Look = Look::Rows(Rows {
    first: 0.35,
    storey: 9.0,
    wide: 2.3,
    high: 2.3,
    every: 3.1,
    frame: M(Mat::Charcoal),
    ledge: None,
});

static BLOCKS: [Block; 3] = [
    Block {
        plan: Cow::Borrowed(&P0),
        foot: 3.0,
        top: 8.9,
        wall: TAN,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P1),
        foot: 3.0,
        top: 8.9,
        wall: TAN,
        look: Look::Blank,
    },
    Block {
        plan: Cow::Borrowed(&P2),
        foot: 3.0,
        top: 10.7,
        wall: TAN,
        look: SHOP,
    },
];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 5] = [
    ([-456.6, -154.1], [1.8, 1.1, 1.4], 8.9),
    ([-473.7, -138.2], [1.8, 1.1, 1.4], 10.7),
    ([-475.6, -143.5], [1.8, 1.1, 1.4], 10.7),
    ([-480.0, -164.0], [1.8, 1.1, 1.4], 8.9),
    ([-459.0, -164.0], [1.8, 1.1, 1.4], 8.9),
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-475.0, -164.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xe2e1dc));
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
    at: [-494.0, -126.0, 0.0],
    floor: 5.0,
    lumps: &[],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[1.6, 64.2], [43.6, 64.0], [43.6, 52.0], [1.4, 52.0]])],
        paths: &[
            (Mat::WhitePaint, &[[4.0, 63.8], [4.0, 59.0]], 0.1),
            (Mat::WhitePaint, &[[6.7, 63.8], [6.7, 59.0]], 0.1),
            (Mat::WhitePaint, &[[9.4, 63.8], [9.4, 59.0]], 0.1),
            (Mat::WhitePaint, &[[12.1, 63.8], [12.1, 59.0]], 0.1),
            (Mat::WhitePaint, &[[14.8, 63.8], [14.8, 59.0]], 0.1),
            (Mat::WhitePaint, &[[17.5, 63.8], [17.5, 59.0]], 0.1),
            (Mat::WhitePaint, &[[20.2, 63.8], [20.2, 59.0]], 0.1),
            (Mat::WhitePaint, &[[22.9, 63.8], [22.9, 59.0]], 0.1),
            (Mat::WhitePaint, &[[25.6, 63.8], [25.6, 59.0]], 0.1),
            (Mat::WhitePaint, &[[28.3, 63.8], [28.3, 59.0]], 0.1),
            (Mat::WhitePaint, &[[31.0, 63.8], [31.0, 59.0]], 0.1),
            (Mat::WhitePaint, &[[4.0, 57.0], [4.0, 52.2]], 0.1),
            (Mat::WhitePaint, &[[6.7, 57.0], [6.7, 52.2]], 0.1),
            (Mat::WhitePaint, &[[9.4, 57.0], [9.4, 52.2]], 0.1),
            (Mat::WhitePaint, &[[12.1, 57.0], [12.1, 52.2]], 0.1),
            (Mat::WhitePaint, &[[14.8, 57.0], [14.8, 52.2]], 0.1),
            (Mat::WhitePaint, &[[17.5, 57.0], [17.5, 52.2]], 0.1),
            (Mat::WhitePaint, &[[20.2, 57.0], [20.2, 52.2]], 0.1),
            (Mat::WhitePaint, &[[22.9, 57.0], [22.9, 52.2]], 0.1),
            (Mat::WhitePaint, &[[25.6, 57.0], [25.6, 52.2]], 0.1),
            (Mat::WhitePaint, &[[28.3, 57.0], [28.3, 52.2]], 0.1),
            (Mat::WhitePaint, &[[31.0, 57.0], [31.0, 52.2]], 0.1),
        ],
        lot: &[
            [-449.29, -152.9],
            [-449.62, -190.35],
            [-493.2, -190.71],
            [-496.01, -151.99],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
