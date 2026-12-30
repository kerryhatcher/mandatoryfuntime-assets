//! 894 College Street: a white brick restaurant with large black-framed windows by the railway bridge, with a garden behind and a car park beside it.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. The
//! restaurant can be walked into. Sources are in `notes/college-street-844-1156.md` in the research cache.

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::city::{
    Mat, Scene,
    world::{
        campus::{self, Block, Look},
        home::*,
        kit::Model,
        parcel::*,
    },
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0509"],
    address: "894 College Street",
    evidence: &[
        Evidence {
            what: "Outline, heights of the roofs, machines on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: white painted brick, two rows of dark-framed windows round a turquoise door, black lanterns, number on the wall",
            known: Known::Seen,
            from: "Photo of a preservation award",
        },
        Evidence {
            what: "Garden, tables on the pavement, car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Side and back walls, and how the windows are spread",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Envelope: black pendant lamps, dark shelves with bottles behind the bar, a pale pink wall, wooden tables",
            known: Known::Seen,
            from: "Photo on Visit Macon's page of the restaurant",
        },
        Evidence {
            what: "The plan of the inside: where the bar, kitchen and toilets are",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

const P1: [[f32; 2]; 4] = [
    [-898.79, 1090.64],
    [-905.17, 1098.08],
    [-909.19, 1094.63],
    [-902.82, 1087.19],
];

static BLOCKS: [Block; 1] = [Block {
    plan: Cow::Borrowed(&P1),
    foot: 33.0,
    top: 38.9,
    wall: C(0x8b7a68),
    look: Look::Blank,
}];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 3] = [
    ([-913.63, 1086.74], [1.8, 1.1, 1.4], 39.9),
    ([-909.24, 1088.53], [1.8, 1.1, 1.4], 39.9),
    ([-920.35, 1082.29], [1.8, 1.1, 1.4], 39.9),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(-916.5, 1081.64),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops().into_iter().chain(campus::tops(&BLOCKS)).collect(),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xe2e1dc));
        machines(s);
        HOME.draw(s, &MODEL);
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
    at: [-922.4, 1070.39, 130.63],
    floor: 34.35,
    coat: Coat {
        wall: C(0xe6e5df),
        boards: None,
        base: C(0xcfcdc6),
        trim: C(0x2e3133),
        shutter: C(0x2a302e),
        roof: C(0xe2e1dc),
        door: C(0x5fa9a3),
    },
    parts: &[Part::new([0.0, 0.0, 9.8, 25.8], 5.55, 0.0, Crown::Flat(0.0))],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[4.9], 0.5, [0.0, 2.3]),
                hole(Kind::Fixed([1, 1]), &[2.9, 6.9], 0.95, [0.75, 2.35]),
                hole(Kind::Fixed([1, 1]), &[2.9, 4.9, 6.9], 0.9, [2.6, 4.2]),
            ],
        ),
        (
            On::Right(9.8),
            &[hole(Kind::Fixed([1, 1]), &[3.0, 7.0, 11.0], 0.95, [0.95, 2.6])],
        ),
    ],
    lumps: &[
        ([0.75, -0.16, 0.95, 0.0], 1.85, 2.3, C(0x1d1d1e)),
        ([8.85, -0.16, 9.05, 0.0], 1.85, 2.3, C(0x1d1d1e)),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[10.70, -3.69], [27.20, 0.81], [27.19, 32.81], [10.69, 32.80]],
            ),
            (
                Mat::Paver,
                &[[-0.31, 31.40], [15.69, 31.41], [15.68, 45.81], [-0.31, 45.80]],
            ),
        ],
        paths: &[
            (Mat::WhitePaint, &[[11.10, 4.80], [16.10, 4.80]], 0.1),
            (Mat::WhitePaint, &[[11.11, 7.80], [16.10, 7.80]], 0.1),
            (Mat::WhitePaint, &[[11.10, 10.80], [16.09, 10.80]], 0.1),
            (Mat::WhitePaint, &[[11.10, 13.80], [16.10, 13.80]], 0.1),
            (Mat::WhitePaint, &[[11.09, 16.80], [16.10, 16.80]], 0.1),
            (Mat::WhitePaint, &[[11.10, 19.80], [16.09, 19.80]], 0.1),
            (Mat::WhitePaint, &[[11.10, 22.80], [16.09, 22.80]], 0.1),
            (Mat::WhitePaint, &[[11.09, 25.80], [16.10, 25.80]], 0.1),
            (Mat::WhitePaint, &[[11.09, 28.80], [16.09, 28.80]], 0.1),
        ],
        trees: &[[-889.0, 1129.0, 3.0, 20.0]],
        lot: &[
            [-886.38, 1130.77],
            [-896.79, 1118.94],
            [-889.85, 1112.26],
            [-882.78, 1102.96],
            [-924.09, 1071.29],
            [-938.56, 1099.91],
            [-914.35, 1135.82],
            [-909.2, 1144.13],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_894",
    storeys: &[[0.0, 4.5]],
    trim: C(0xeae8e0),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 9.8, 15.0],
        }, // dining room and bar
        Section {
            level: 0,
            plan: [0.0, 15.0, 6.5, 25.8],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.5, 15.0, 7.9, 25.8],
        }, // corridor
        Section {
            level: 0,
            plan: [7.9, 15.0, 9.8, 17.6],
        }, // toilet
        Section {
            level: 0,
            plan: [7.9, 17.6, 9.8, 20.2],
        }, // toilet
        Section {
            level: 0,
            plan: [7.9, 20.2, 9.8, 25.8],
        }, // store
    ],
};
