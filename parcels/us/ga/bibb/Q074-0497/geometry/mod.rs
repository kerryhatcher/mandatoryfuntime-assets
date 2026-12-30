//! St. Joseph's Catholic School, 905 High Street: wings of red brick round a yard with an artificial lawn, and the gym
//! of 2013 on Washington Avenue, Monsignor John Cuddy Hall. The gym's building can be walked into. The other wings are
//! shown from outside, as nothing was found of their rooms.
//!
//! Its own axes have `u` to the east along High Street, and `v` in from there to the north, as far as Washington Avenue.
//! Heights are above the lab's floor, 103.0 m above sea level. Pupils and staff are never shown. Sources are in
//! `docs/research/high-st-905.md`.

mod gym;
mod outside;
mod walls;

mod yard;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{facade::*, house::Site, kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0497", "Q074-0498", "Q074-0494", "Q074-0495", "Q074-0496"],
    address: "905 High St",
    evidence: &[
        Evidence {
            what: "Outlines, roofs, machines on them, yard, walks, walls and car park",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front on High Street",
            known: Known::Seen,
            from: "Packet of Planning and Zoning, August 2023, and the architect's photos",
        },
        Evidence {
            what: "Front on Washington Avenue, its ends, and the sides of the yard",
            known: Known::Seen,
            from: "Street View of 2023 and slanted views, sent by the owner",
        },
        Evidence {
            what: "Gym, gallery, stand, stage and the seat behind the arched window",
            known: Known::Seen,
            from: "Photos of the builder and the architect, and a video of the dedication in January 2014",
        },
        Evidence {
            what: "Height of the gym's floor, from 13 steps in a photo and the ground at the western door",
            known: Known::Seen,
            from: "The architect's photo",
        },
        Evidence {
            what: "Three classrooms, kitchen, washrooms, passage and the rooms beside the stage: that there are such rooms is stated, where they are is not",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows on the eastern and northern sides of the white-roofed hall",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-499.6, 396.3),
        Vec2::new(-565.3, 389.9),
        Vec2::new(-539.1, 386.9),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-520.7, 434.7),
    open_ground: false,

    cellars: || {
        CELLARS
            .iter()
            .copied()
            .chain(outside::STAIRS.iter().map(|stair| (stair.plan(), stair.low - 0.4)))
            .map(|(plan, y)| (SITE.plan(plan), y))
            .collect()
    },
    doors: gym::doors,

    tops: || {
        MASSES
            .iter()
            .map(|m| (SITE.outline(m.plan), m.top + 1.4))
            .chain([
                (SITE.plan([6.4, 56.4, 36.8, 86.0]), 39.8),
                (SITE.plan([-7.0, 52.6, 6.4, 88.5]), 37.9),
                (SITE.plan([36.8, 52.6, 47.1, 87.7]), 37.9),
            ])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        walls::draw(s);
        gym::draw(s);
        outside::draw(s);
        yard::draw(s);
    },
    ground: yard::ground,
};

/// The floor of the gym and of the rooms level with it, and that of the gallery, which is level with the yard.
const GROUND: f32 = 29.15;
const FLOOR: f32 = 31.25;
const STAGE: f32 = 30.25;
/// The porches on High Street: at the main door and at the eastern end.
const HIGH_FLOOR: f32 = 31.42;
const LOW_FLOOR: f32 = 30.95;
/// How thick the walls of the gym's building are.
const THICK: f32 = 0.3;

/// The rooms of the gym's building, between their walls.
const HALL: [f32; 4] = [6.7, 56.7, 36.5, 85.1];
const WEST: [f32; 4] = [-6.7, 66.3, 6.4, 87.8];
const EAST: [f32; 4] = [36.8, 63.15, 46.8, 87.0];
const KITCHEN: [f32; 4] = [-2.9, 57.3, 6.4, 66.0];
const WASH: [f32; 4] = [36.8, 56.7, 46.8, 62.85];
const SEAT: [f32; 4] = [18.3, 52.9, 24.0, 56.7];
const PORCHES: [[f32; 4]; 2] = [[8.2, 52.9, 18.0, 56.4], [24.3, 52.9, 33.3, 56.4]];
const WEST_PORCH: [f32; 4] = [0.2, -2.4, 20.2, 2.4];
const EAST_PORCH: [f32; 4] = [69.7, -3.3, 84.1, 0.0];

/// Where the ground is cut away for a floor. These go under the walls too, so that no ground shows in a doorway.
const CELLARS: &[([f32; 4], f32)] = &[
    ([6.4, 56.4, 36.8, 85.4], GROUND),
    ([-7.0, 66.0, 6.4, 88.1], GROUND),
    ([36.8, 63.0, 47.1, 87.3], GROUND),
    ([-3.2, 57.0, 6.4, 66.0], FLOOR),
    ([36.8, 56.4, 47.1, 63.0], FLOOR),
    ([18.0, 52.6, 24.3, 56.4], FLOOR),
    (PORCHES[0], FLOOR),
    (PORCHES[1], FLOOR),
    (WEST_PORCH, HIGH_FLOOR),
    (EAST_PORCH, LOW_FLOOR),
];

/// A part of the school that is only shown from outside.
struct Mass {
    plan: &'static [[f32; 2]],
    foot: f32,
    top: f32,
    /// How far the wall goes up past the roof.
    over: f32,
    cover: Mat,
}

/// The western wall of the western wing: the edge of its roof in the lidar, every 2.5 m, to about 0.3 m. The porch before it reaches 0.6 m farther west.
const WEST_WALL: f32 = 0.8;

const MASSES: &[Mass] = &[
    // The wing along High Street, with its arm to the north at the eastern end.
    Mass {
        plan: &[
            [13.6, 2.4],
            [20.0, 2.4],
            [20.0, -0.3],
            [69.7, -0.3],
            [69.7, 32.2],
            [61.3, 32.2],
            [61.3, 18.3],
            [13.6, 18.3],
        ],
        foot: 29.5,
        top: 35.5,
        over: 0.55,
        cover: Mat::Shingle,
    },
    // The western wing, and the lower part round its northern end.
    Mass {
        plan: &[
            [WEST_WALL, 2.4],
            [13.6, 2.4],
            [13.6, 38.5],
            [3.3, 38.5],
            [3.3, 31.0],
            [WEST_WALL, 31.0],
        ],
        foot: 29.5,
        top: 36.6,
        over: 0.12,
        cover: Mat::Shingle,
    },
    Mass {
        plan: &[
            [WEST_WALL, 31.0],
            [3.3, 31.0],
            [3.3, 38.5],
            [11.5, 38.5],
            [11.5, 42.3],
            [WEST_WALL, 42.3],
        ],
        foot: 29.5,
        top: 35.5,
        over: 0.2,
        cover: Mat::Shingle,
    },
    // The hall with a white roof: its front part, and the two storeys behind.
    Mass {
        plan: &[[69.7, 0.0], [84.1, 0.0], [84.1, 22.7], [69.7, 22.7]],
        foot: 28.0,
        top: 35.4,
        over: 0.12,
        cover: Mat::Trim,
    },
    Mass {
        plan: &[
            [69.3, 22.7],
            [82.4, 22.7],
            [82.4, 46.8],
            [56.8, 46.8],
            [56.8, 38.6],
            [53.5, 38.6],
            [53.5, 32.2],
            [69.3, 32.2],
        ],
        foot: 28.5,
        top: 39.5,
        over: 0.1,
        cover: Mat::Trim,
    },
    // The two bays of the gym's building on the yard, which have no windows.
    Mass {
        plan: &[
            [0.0, 52.8],
            [8.2, 52.8],
            [8.2, 56.4],
            [6.4, 56.4],
            [6.4, 57.0],
            [0.0, 57.0],
        ],
        foot: 29.5,
        top: 35.8,
        over: 0.7,
        cover: Mat::Roof,
    },
    Mass {
        plan: &[[33.3, 52.7], [42.0, 52.7], [42.0, 56.4], [33.3, 56.4]],
        foot: 29.0,
        top: 35.8,
        over: 0.7,
        cover: Mat::Roof,
    },
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-552.0, 461.5, -26.5));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in MASSES {
        let coping = if part.cover == Mat::Trim { Mat::Trim } else { Mat::Cream };
        m.mass(
            Mat::OrangeBrick,
            part.cover,
            coping,
            SITE.outline(part.plan),
            part.foot,
            part.top,
            part.top + part.over,
        );
    }
    walls::build(&mut m);
    gym::build(&mut m);
    outside::build(&mut m);
    yard::build(&mut m);
    m
});

const BRICK: Ink = M(Mat::OrangeBrick);
const STONE: Ink = M(Mat::Cream);
const FRAME: Ink = C(0xd9dcdc);
const PANES: Ink = C(0x39454d);
const DARK: Ink = C(0x22262a);
const BLUE: Ink = C(0x1f2c63);
const STEEL: Ink = C(0xa9adb0);

/// The way in the plan as a way on the map.
fn way(u: f32, v: f32) -> Vec2 {
    SITE.0.u * u + SITE.0.v * v
}
