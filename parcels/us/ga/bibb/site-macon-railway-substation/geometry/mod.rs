//! The Macon Railway and Light Company Substation, 1015 Riverside Drive: a brick hall of 1915 that made power for the
//! streetcars, and has been a restaurant and a dance hall since. It stands on the bluff between Riverside Drive and Rose
//! Hill Cemetery, with its front to the drive at its east end and a whole storey more on its north side.
//!
//! Its own frame has `u` to the right along the front, as seen from the drive, and `v` in from there. Heights are above the
//! lab's floor, 103.0 m above sea level. It can be walked into, but for the newer part
//! at its side. Sources are in `docs/research/macon-railway-substation.md`.

mod outside;
mod roofs;
mod rooms;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        campus::{self, Block, Look},
        house::*,
        kit::Model,
        outdoors::up,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "1015 Riverside Dr",
    evidence: &[
        Evidence {
            what: "Walls, the stepped front, roofs, the newer part at the side, the front canopy and the iron stair",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front, north side and south side: windows, doors, piers and corbels",
            known: Known::Seen,
            from: "Photos of January 2006 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of the windows and doors, scaled from the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How far the side canopy reaches, and how the iron stair ends",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back wall, most of which no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The colours of the canopies, shutters and newer part: the photos are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The main floor and the loft: rooms, wells, stairs, stage and bars, as in 2006",
            known: Known::Seen,
            from: "Floor plan, not to scale, and photos 8 to 12 of January 2006 in the National Register nomination",
        },
        Evidence {
            what: "The dining room and the snack bar in the basement",
            known: Known::Seen,
            from: "Photos 13 and 14 of January 2006 in the National Register nomination",
        },
        Evidence {
            what: "Where the walls of the basement stand, its stair, the uses of the small rooms, and the colours inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What the inside has become since 2006",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-699.0, -467.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        roofs::draw(s);
        HOME.draw(s, &HOME_MODEL);
        rooms::trusses(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
    },
    ground: |s, tile| {
        for (mat, plan) in PAVED {
            s.lay(tile, mat, &SITE.plan(plan), 2);
        }
        for bed in BEDS {
            s.lay(tile, Mat::Mulch, &SITE.plan(bed), 1);
        }
    },
};

const PAINT: Paint = Paint {
    trim: C(0xe6e2d7),
    shade: C(0xc9c4b7),
    shutter: C(0x4a3b30),
};
const WHITE: Ink = PAINT.trim;
const BRICK: Ink = M(Mat::RedBrick);
const COPING: Ink = C(0x7a4a3f);
const SIDING: Ink = C(0xb9b3a4);

const FOOT: f32 = -2.0;
/// Where the walls stop and the parapets begin.
const TOP: f32 = 11.1;
/// The head of the brick panels between the piers.
const HEAD: f32 = 10.75;

/// The walls: `[u0, v0, u1, v1]`. The hall is widest at the front, and steps in twice on its left.
const FRONT: [f32; 4] = [-8.2, 1.7, 8.9, 15.8];
const MIDDLE: [f32; 4] = [-5.6, 15.8, 8.9, 20.8];
const REAR: [f32; 4] = [-2.3, 20.8, 8.9, 41.5];
/// The newer part, in the corner that the steps leave.
const ANNEX: [f32; 4] = [-8.5, 21.8, -2.3, 34.3];

const PAVED: [(Mat, [f32; 4]); 3] = [
    (Mat::Concrete, [-13.8, 0.8, -8.2, 9.4]),
    (Mat::Concrete, [-0.9, -2.6, 1.7, 1.7]),
    (Mat::Asphalt, [9.0, 5.0, 44.0, 68.0]),
];
const BEDS: [[f32; 4]; 2] = [[-7.6, -0.7, 8.6, 1.7], [-12.8, 9.6, -9.0, 33.6]];
const BUSHES: [[f32; 3]; 4] = [[-4.6, 0.7, 0.6], [-2.2, 0.7, 0.5], [2.9, 0.7, 0.5], [5.4, 0.7, 0.45]];

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-679.0, -464.0, -90.5));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(ANNEX, 9.1, SIDING)]
        .map(|(plan, top, wall)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall,
            look: Look::Blank,
        })
        .into()
});
