//! 869 Walnut Street: a shop of 1969 with a dark glass front between white piers and a band of white panels, and a car park before it.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. It cannot be
//! walked into. Sources are in `notes/walnut-street.md` in the research cache.

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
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
    numbers: &["Q074-0102"],
    address: "869 Walnut Street",
    evidence: &[
        Evidence {
            what: "Outline and height of the front part",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: piers, number, panels, glass, doors and the red sign",
            known: Known::Seen,
            from: "Photo and drawing in a county planning packet of September 2024",
        },
        Evidence {
            what: "The lower back part, the machines on the roof, the car park and the white wall beside it",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The height of the back part, and the side and back walls, which no photo shows",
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
    ..Parcel::EMPTY
};

const WHITE: Ink = C(0xe9e8e3);
const DARK: Ink = C(0x24272a);
const FRONT: [[f32; 2]; 4] = [[-446.6, -230.6], [-433.0, -230.6], [-433.0, -251.0], [-446.6, -251.0]];
const BACK: [[f32; 2]; 4] = [[-446.6, -251.0], [-435.4, -251.0], [-435.4, -264.0], [-446.6, -264.0]];
const GROUND: f32 = -0.45;

static BLOCKS: [Block; 2] = [
    Block {
        plan: Cow::Borrowed(&FRONT),
        foot: -1.0,
        top: 4.0,
        wall: WHITE,
        look: Look::Blank,
    },
    Block {
        plan: Cow::Borrowed(&BACK),
        foot: -1.0,
        top: 3.3,
        wall: C(0xb9aa93),
        look: Look::Blank,
    },
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-441.0, -240.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, WHITE);
        front(s);
        HOME.draw(s, &MODEL);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();

    m.sign(
        "PIXEL PINE WORKSHOP",
        Mat::RedCloth,
        Vec2::new(-438.6, -229.86),
        3.42,
        Vec2::Y,
        0.045,
    );
    m.sign(
        "TECHNOLOGIES",
        Mat::RedCloth,
        Vec2::new(-437.6, -229.86),
        3.0,
        Vec2::Y,
        0.018,
    );
    m.sign("869", Mat::Charcoal, Vec2::new(-446.3, -229.96), 2.4, Vec2::Y, 0.022);
    m
});

fn front(s: &mut Scene) {
    let face = Face::new(Vec3::new(-446.6, GROUND, -230.6), Vec3::Z);
    // The piers stand proud of the glass, and the band of eleven panels hangs over it.
    for u in [[0.0, 0.6], [13.0, 13.6]] {
        slab(s, WHITE, face, u, [-0.3, 4.55], [-0.01, 0.62]);
    }
    slab(s, C(0xc9c9c4), face, [0.6, 13.0], [3.05, 4.3], [-0.01, 0.66]);
    for i in 0..11 {
        let u = 0.6 + 12.4 / 11.0 * i as f32;
        slab(
            s,
            WHITE,
            face,
            [u + 0.02, u + 12.4 / 11.0 - 0.02],
            [3.08, 4.27],
            [0.66, 0.69],
        );
    }
    slab(s, M(Mat::Glass), face, [0.6, 13.0], [0.12, 3.05], [-0.01, 0.03]);
    slab(s, DARK, face, [0.6, 13.0], [-0.2, 0.12], [-0.01, 0.07]);
    for i in 0..=8 {
        let u = 0.62 + 1.54 * i as f32;
        slab(s, DARK, face, [u - 0.03, u + 0.03], [0.12, 3.05], [0.03, 0.08]);
    }
    slab(s, DARK, face, [0.6, 13.0], [2.2, 2.27], [0.03, 0.07]);
    // The two leaves of the door, a little right of the middle.
    for u in [6.82, 7.7] {
        slab(s, DARK, face, [u, u + 0.84], [0.12, 0.3], [0.03, 0.09]);
        slab(
            s,
            C(0xb9bcbd),
            face,
            [
                if u < 7.0 { u + 0.72 } else { u + 0.09 },
                if u < 7.0 { u + 0.76 } else { u + 0.13 },
            ],
            [0.9, 1.5],
            [0.09, 0.13],
        );
    }
    for x in [-446.0, -443.0, -440.7, -437.3] {
        block(
            s,
            C(0x9a9d9e),
            Vec3::new(x + 0.4, 3.28 + 0.45, -253.0),
            Vec3::X,
            Vec3::new(1.0, 0.9, 0.9),
        );
        drum(s, DARK, [x + 0.4, -253.0], (4.16, 0.3), (4.21, 0.3), 10, 0.0);
    }
}

/// The car park, and what stands beside the shop.
pub static HOME: Home = Home {
    at: [-446.9, -230.4, 0.0],
    floor: GROUND,
    lumps: &[([15.3, -11.4, 15.5, 3.6], -0.4, 1.1, C(0xe4e2dc))],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [-3.4, -11.6],
                [15.0, -11.6],
                [15.0, -0.1],
                [-0.4, -0.1],
                [-0.4, 21.0],
                [-3.0, 21.0],
            ],
        )],
        paths: &[
            (Mat::WhitePaint, &[[-1.0, -0.4], [-1.0, -5.6]], 0.1),
            (Mat::WhitePaint, &[[1.7, -0.4], [1.7, -5.6]], 0.1),
            (Mat::WhitePaint, &[[4.4, -0.4], [4.4, -5.6]], 0.1),
            (Mat::WhitePaint, &[[7.1, -0.4], [7.1, -5.6]], 0.1),
            (Mat::WhitePaint, &[[9.8, -0.4], [9.8, -5.6]], 0.1),
            (Mat::WhitePaint, &[[12.5, -0.4], [12.5, -5.6]], 0.1),
        ],
        lot: &[
            [-431.8, -264.8],
            [-449.7, -265.2],
            [-449.9, -246.8],
            [-450.7, -232.5],
            [-449.8, -218.2],
            [-431.9, -217.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
