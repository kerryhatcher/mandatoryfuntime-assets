//! The First Baptist Church of Christ at Macon, 511 High Place: a red brick Gothic church dedicated in 1887, with two
//! unlike towers, and the brick education wing beside it. It is across High Place from St. Joseph's.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The front faces `+x`. The inside is not modelled. Sources are in `docs/research/first-baptist-church-of-christ.md`.

mod front;
mod grounds;
mod sides;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0493"],
    address: "511 High Place",
    evidence: &[
        Evidence {
            what: "Outline, roofs, ridges, both towers, chimney and the wing",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front: gable with its great window, three pointed doors, stages of the towers, stone bands, roofs and finials",
            known: Known::Seen,
            from: "Photos of 2009 to 2023 on hmdb.org and waymarking.com",
        },
        Evidence {
            what: "Colour of the brick",
            known: Known::Measured,
            from: "Sunlit walls in five photos, on hmdb.org, waymarking.com and a blog",
        },
        Evidence {
            what: "Washington Avenue side: turret, windows on two levels, buttresses and small dormers",
            known: Known::Seen,
            from: "Photo of November 2023 on hmdb.org",
        },
        Evidence {
            what: "Steps, walks, beds, retaining wall, lamps and the historical marker",
            known: Known::Seen,
            from: "The same photos and the aerial of 2025",
        },
        Evidence {
            what: "Heights of windows, doors and bands",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "South side of the church, the back, the court between church and wing, and the wing's south and west walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which shrub grows where",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside: not modelled, and the doors do not open",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-440.0, 355.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || MASSES.iter().map(|m| (rect(m.0), m.2)).collect(),

    contents: |s| {
        MODEL.draw(s);
        sides::draw(s);
        front::draw(s);
        grounds::draw(s);
    },
    ground: |_, _| {},
};

/// Its own brick, a bright orange red, not the one that other buildings share.
const BRICK: Ink = C(BRICK_RGB);
const BRICK_RGB: u32 = 0xbf7e59;
const STONE: Ink = C(0xd6ccb4);
/// Darker brick in relief, for the bands of pattern.
const PATTERN: Ink = C(0x9c7a5c);
const SHINGLE: Ink = C(0x4a4746);
const COPPER: Ink = C(0x6b7f78);
const WHITE: Ink = C(0xe6e4dc);

/// The middles of the three doors, along the front.
const NORTH_DOOR: f32 = 322.7;
const DOOR: f32 = 331.2;
const SOUTH_DOOR: f32 = 338.6;
/// The floor inside the doors.
const FLOOR: f32 = 26.3;

/// The body of the church, from and to, with its eaves and ridge.
const NAVE: [f32; 4] = [-458.5, 321.3, -426.4, 341.2];
const EAVES: f32 = 34.2;
const RIDGE: f32 = 45.3;
const NARTHEX: [f32; 4] = [-426.4, 325.8, -423.2, 336.4];
/// The tall tower, at the corner of Washington Avenue, with the foot and ridge of its gabled roof.
const TALL: [f32; 4] = [-428.1, 319.7, -422.2, 325.8];
const TALL_ROOF: [f32; 2] = [53.4, 59.8];
const SMALL: [f32; 4] = [-428.0, 336.4, -423.4, 340.8];
const SMALL_ROOF: [f32; 2] = [45.2, 51.2];
const LINK: [f32; 4] = [-434.0, 340.8, -423.0, 346.2];
const WING: [f32; 4] = [-455.2, 344.2, -423.0, 364.4];
const WING_TOP: [f32; 2] = [33.0, 36.0];
const PORCH: [f32; 4] = [-453.6, 364.4, -445.4, 370.0];

/// Each part that stands on the ground, with its foot and its highest point.
static MASSES: [([f32; 4], f32, f32); 10] = [
    (NAVE, 21.0, RIDGE),
    (NARTHEX, 23.0, 33.4),
    (TALL, 21.0, TALL_ROOF[1]),
    (SMALL, 23.0, SMALL_ROOF[1]),
    (LINK, 23.0, 34.4),
    (WING, 22.0, WING_TOP[1]),
    ([-448.0, 341.2, -435.0, 344.2], 22.0, 33.2),
    (PORCH, 22.0, 33.0),
    ([-461.6, 322.4, -458.5, 330.0], 22.0, 31.4),
    ([-460.9, 325.7, -459.3, 327.5], 22.0, 44.0),
];

fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    grounds::build(&mut m);
    m
});
