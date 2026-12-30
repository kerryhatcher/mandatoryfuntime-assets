//! The Cowles House, 988 Bond Street, now Mercer's Woodruff House: a stucco mansion of 1836 on the top of the hill, with
//! Roman Doric columns on three sides, a low wing at each end behind, two outbuildings, and a carved garden house.
//!
//! Its front looks east. Heights are above the lab's floor, 103.0 m above sea level. The two storeys of the main
//! house can be walked into; the wings and the outbuildings are closed, as no source shows them inside. Sources are in `docs/research/cowles-house.md`.

mod garden;
mod house;
mod roof;
mod rooms;
mod stair;

mod wings;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{handrail, rect, round, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "988 Bond St",
    also: &[
        Vec2::new(-770.4, -56.0),
        Vec2::new(-784.6, -54.0),
        Vec2::new(-785.0, -87.5),
    ],
    evidence: &[
        Evidence {
            what: "Outlines, eaves, roofs, dome, chimneys, garden house and walks",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, columns, balcony, door, gate and colours",
            known: Known::Seen,
            from: "Photos on Flickr by drivebybiscuits1 and denisbin, and two on Wikimedia Commons",
        },
        Evidence {
            what: "Garden house, south wing, and the back",
            known: Known::Seen,
            from: "Photos of 1971 in the National Register nomination",
        },
        Evidence {
            what: "Heights of the portico floor and the windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the sides, the back, the wings and the outbuildings, and the covered walk",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Hall with its arch, pillars, medallion, lamp and front door, and the winding stair behind it with a door under it",
            known: Known::Seen,
            from: "Photos of 1971 in the National Register nomination, 71000251, negatives 49-12A and 49-13A",
        },
        Evidence {
            what: "The stair goes up to the cupola, and a ballroom took the whole width of the house",
            known: Known::Seen,
            from: "The text of the National Register nomination, 71000251",
        },
        Evidence {
            what: "On which floor the ballroom was, the way of the stair over the upper floor, all other rooms, doors, colours inside and furniture",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Car park, walks, retaining wall, clipped shrubs and the machines by the north wing",
            known: Known::Measured,
            from: "County aerial photo of 2025 and USGS lidar",
        },
        Evidence {
            what: "The cellar, the wings and the outbuildings are closed, as nothing shows them inside",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-758.5, -72.5),
    open_ground: false,

    cellars: || {
        HOME.cellars()
            .into_iter()
            .chain([(stair::room(), FLOOR), (rect(PORTICO), FLOOR)])
            .collect()
    },
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &WALLED);
        HOME.draw(s, &HOME_MODEL);
        stair::draw(s);
        house::draw(s);
        roof::draw(s);
        wings::draw(s);
        garden::draw(s);
        MODEL.draw(s);
    },
    ground: garden::ground,
};

const STUCCO: Ink = C(0xdccfb4);
const WHITE: Ink = C(0xece6d8);
const SHADE: Ink = C(0xcfc6b2);
const GREEN: Ink = C(0x1f2a25);
const IRON: Ink = C(0x23282a);
const RED: Ink = C(0x9a4b41);

const FOOT: f32 = 38.0;
const FLOOR: f32 = 40.6;
/// The middle of the front.
const MIDDLE: f32 = -72.5;
const FRONT: f32 = -753.3;
const BACK: f32 = -766.0;
const NORTH: f32 = MIDDLE - 8.0;
const SOUTH: f32 = MIDDLE + 8.0;
/// The floor under the columns, and the edge of the eaves.
const PORTICO: [f32; 4] = [-766.0, -83.95, -749.85, -61.05];
const EAVES: [f32; 4] = [-766.9, -84.5, -749.3, -60.5];
const ROW: f32 = -750.45;
const WINGS: [[f32; 4]; 2] = [[-774.9, -94.5, -765.8, -83.6], [-774.9, -61.4, -765.8, -50.5]];
const LINK: [f32; 4] = [-771.8, -83.6, BACK, -61.4];
const OUTBUILDINGS: [[f32; 4]; 2] = [[-788.7, -95.6, -781.3, -79.5], [-788.1, -61.7, -781.2, -46.3]];

/// Eight columns in front, and five more down each side.
fn columns() -> Vec<Vec2> {
    let mut all = [-10.9, -7.9, -5.0, -2.05, 2.05, 5.0, 7.9, 10.9]
        .map(|z: f32| Vec2::new(ROW, MIDDLE + z))
        .to_vec();
    for i in 1..6 {
        all.extend([-10.9, 10.9].map(|z: f32| Vec2::new(ROW - i as f32 * 2.8, MIDDLE + z)));
    }
    all
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |r: [f32; 4], top: f32| Block {
        plan: Cow::Owned(rect(r)),
        foot: FOOT,
        top,
        wall: STUCCO,
        look: Look::Blank,
    };
    vec![
        block([BACK, NORTH, FRONT, SOUTH], 49.6),
        block(LINK, 44.5),
        block(WINGS[0], 45.7),
        block(WINGS[1], 45.7),
        block(OUTBUILDINGS[0], 44.3),
        block(OUTBUILDINGS[1], 44.3),
    ]
});

pub use rooms::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());
/// The blocks without rooms, and the wall behind the stair.
static WALLED: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let back = Block {
        plan: Cow::Owned(stair::back()),
        foot: FOOT,
        top: 49.6,
        wall: STUCCO,
        look: Look::Blank,
    };
    BLOCKS[1..].iter().cloned().chain([back]).collect()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [x0, z0, x1, z1] = PORTICO;
    for r in [[FRONT, z0, x1, z1], [x0, z0, FRONT, NORTH], [x0, SOUTH, FRONT, z1]] {
        m.floor(rect(r), FLOOR, 0.14, Mat::Concrete, Mat::Concrete);
    }
    // A solid right behind the steps would hold who comes down them.
    let [a, b, c] = [x1 - 0.35, MIDDLE - 1.64, MIDDLE + 1.64];
    for r in [
        [FRONT, z0, a, z1],
        [a, z0, x1, b],
        [a, c, x1, z1],
        [x0, z0, FRONT, NORTH],
        [x0, SOUTH, FRONT, z1],
    ] {
        m.solid(Mat::Concrete, rect(r), FOOT, FLOOR - 0.14);
    }
    m.show(Mat::Concrete, rect([a, b, x1, c]), FOOT, FLOOR - 0.14);
    let (foot, head) = (Vec2::new(-747.4, MIDDLE), Vec2::new(x1, MIDDLE));
    steps(&mut m, foot, head, 3.2, [map::ground(foot), FLOOR], Mat::Concrete);
    for z in [MIDDLE - 2.0, MIDDLE + 2.0] {
        m.show(Mat::Concrete, rect([x1, z - 0.36, -748.3, z + 0.36]), FOOT, FLOOR);
    }
    garden::gate(&mut m);
    m
});
