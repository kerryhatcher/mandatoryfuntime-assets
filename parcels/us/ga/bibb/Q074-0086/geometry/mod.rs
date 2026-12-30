//! 183 Spring Street: a low flat-roofed building of 1920 at the corner of Walnut Street, with red awnings and walled places to sit outside.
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
    numbers: &["Q074-0086"],
    address: "183 Spring Street",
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
            what: "White roof with skylights and machines, red awnings, walled terraces with round tables, car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "What it is used for, and the inside, which is left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

const BRICK: Ink = C(0x8d5a48);
const TAN: Ink = C(0xc9bda6);

const P0: [[f32; 2]; 4] = [[-546.4, -239.5], [-532.0, -239.5], [-532.0, -225.6], [-546.4, -225.6]];
const P1: [[f32; 2]; 4] = [[-532.0, -239.5], [-525.1, -239.5], [-525.1, -227.6], [-532.0, -227.6]];
const P2: [[f32; 2]; 4] = [[-546.4, -252.8], [-525.3, -252.8], [-525.3, -239.5], [-546.4, -239.5]];
const P3: [[f32; 2]; 4] = [[-550.3, -253.1], [-546.4, -253.1], [-546.4, -243.1], [-550.3, -243.1]];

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

static BLOCKS: [Block; 4] = [
    Block {
        plan: Cow::Borrowed(&P0),
        foot: 0.5,
        top: 8.1,
        wall: BRICK,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P1),
        foot: 0.5,
        top: 7.1,
        wall: BRICK,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P2),
        foot: 0.5,
        top: 7.1,
        wall: BRICK,
        look: SHOP,
    },
    Block {
        plan: Cow::Borrowed(&P3),
        foot: 0.5,
        top: 7.0,
        wall: TAN,
        look: Look::Blank,
    },
];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 5] = [
    ([-543.0, -237.0], [1.8, 1.1, 1.4], 8.1),
    ([-534.0, -231.0], [1.8, 1.1, 1.4], 8.1),
    ([-544.0, -246.0], [1.8, 1.1, 1.4], 7.1),
    ([-530.0, -246.0], [1.6, 1.0, 1.3], 7.1),
    ([-537.0, -248.0], [1.6, 1.0, 1.3], 7.1),
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-540.0, -245.0),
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
    at: [-551.0, -225.0, 0.0],
    floor: 3.2,
    lumps: &[
        ([25.9, 4.0, 28.7, 12.4], 2.0, 2.3, C(0xa5402f)),
        ([25.8, 16.2, 27.0, 27.5], 2.0, 2.25, C(0xa5402f)),
        ([10.4, 12.6, 11.4, 13.6], 4.8, 5.15, C(0x4d5254)),
        ([10.4, 10.2, 11.4, 11.2], 4.8, 5.15, C(0x4d5254)),
        ([10.4, 7.8, 11.4, 8.8], 4.8, 5.15, C(0x4d5254)),
        ([12.3, 12.6, 13.3, 13.6], 4.8, 5.15, C(0x4d5254)),
        ([12.3, 10.2, 13.3, 11.2], 4.8, 5.15, C(0x4d5254)),
        ([12.3, 7.8, 13.3, 8.8], 4.8, 5.15, C(0x4d5254)),
    ],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[-14.6, 28.6], [0.0, 28.6], [0.0, 1.0], [-14.2, 1.0]]),
            (Mat::RedPaver, &[[5.0, 0.4], [5.0, -7.2], [23.4, -7.2], [23.4, 0.4]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[-14.0, 27.5], [-9.4, 27.5]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 24.67], [-9.4, 24.67]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 21.83], [-9.4, 21.83]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 19.0], [-9.4, 19.0]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 16.17], [-9.4, 16.17]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 13.33], [-9.4, 13.33]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 10.5], [-9.4, 10.5]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 7.67], [-9.4, 7.67]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 4.83], [-9.4, 4.83]], 0.1),
            (Mat::WhitePaint, &[[-14.0, 2.0], [-9.4, 2.0]], 0.1),
        ],
        walls: &[
            (&[[4.8, -0.6], [4.8, -7.4], [14.2, -7.4]], 0.2, 1.1, Mat::RedBrick),
            (&[[16.2, -7.4], [23.6, -7.4], [23.6, -0.6]], 0.2, 1.1, Mat::RedBrick),
        ],
        trees: &[[-566.0, -243.0, 2.5, 3.6], [-566.0, -238.5, 2.0, 3.2]],
        lot: &[
            [-546.72, -254.71],
            [-566.84, -254.69],
            [-566.2, -224.72],
            [-525.17, -223.89],
            [-525.34, -253.98],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
