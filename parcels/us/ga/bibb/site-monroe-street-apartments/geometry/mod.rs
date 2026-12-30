//! The Monroe Street Apartments, 641 to 661 Monroe Street: six small homes in one long, low brick row, with a porch along
//! the whole front, and brick gables that rise above the roof at both ends and in the middle.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porches can be walked on. Sources are
//! in `docs/research/monroe-street-apartments.md`.

mod outside;
mod porches;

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
            house::*,
            kit::Model,
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "641-661 Monroe St",
    evidence: &[
        Evidence {
            what: "Walls, roof, porch roof, chimneys and the walk",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Colours of the roof, the south end and the chimneys",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Front, north end and back",
            known: Known::Seen,
            from: "Photos of March 1971 in the National Register nomination",
        },
        Evidence {
            what: "Whether the back porches and front rails are still as they were in 1971",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1206.2, 765.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        porches::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([-15.0, -6.2, 13.4, 1.9]), 1);
        s.lay(tile, Mat::RedPaver, &SITE.plan(WALK), 2);
    },
};

const PAINT: Paint = Paint {
    trim: C(0xefece2),
    shade: C(0xd2ccbc),
    shutter: C(0x2c2f30),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
/// Brick under cream paint.
const WALL: Ink = C(0xe6ddc6);
const ROOF: Ink = C(0x5f6365);

const FOOT: f32 = 17.6;
const FLOOR: f32 = 20.5;
/// The undersides of the roofs at the front and back walls.
const TOP: f32 = 23.75;

/// The walls: `[u0, v0, u1, v1]`.
const HOUSE: [f32; 4] = [-14.0, 3.9, 13.0, 12.6];
const PORCH: [f32; 4] = [-14.0, 2.0, 13.0, 3.9];
const BACK: [f32; 4] = [-14.0, 12.6, 13.0, 14.5];
const WALK: [f32; 4] = [0.25, -7.0, 1.35, 1.5];
/// How wide each of the six homes is.
const HOME: f32 = (HOUSE[2] - HOUSE[0]) / 6.0;

const BUSHES: [[f32; 3]; 11] = [
    [-14.9, 1.1, 1.4],
    [12.6, 0.9, 1.4],
    [-10.0, 1.5, 0.35],
    [-8.4, 1.5, 0.45],
    [-7.6, 1.5, 0.45],
    [-5.7, 1.5, 0.4],
    [-3.4, 1.5, 0.45],
    [-2.1, 1.5, 0.35],
    [2.4, 1.5, 0.4],
    [3.9, 1.5, 0.35],
    [6.5, 1.5, 0.45],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1198.6, 763.0, -104.5));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    vec![Block {
        plan: Cow::Owned(SITE.plan(HOUSE)),
        foot: FOOT,
        top: TOP,
        wall: WALL,
        look: Look::Blank,
    }]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in [PORCH, BACK] {
        m.floor(SITE.plan(deck), FLOOR, 0.14, Mat::Concrete, Mat::Trim);
        // It is dark under the boards, behind the brick piers.
        let v = if deck[1] < HOUSE[1] {
            [deck[1] + 0.25, deck[3]]
        } else {
            [deck[1], deck[3] - 0.35]
        };
        m.solid(
            Mat::Charcoal,
            SITE.plan([deck[0] + 0.02, v[0], deck[2] - 0.02, v[1]]),
            FOOT,
            FLOOR - 0.14,
        );
    }
    let foot = SITE.at(0.8, 1.45);
    steps(
        &mut m,
        foot,
        SITE.at(0.8, PORCH[1]),
        1.5,
        [map::ground(foot), FLOOR],
        Mat::RedBrick,
    );
    for i in 0..6 {
        let u = porches::back_steps(i);
        let foot = SITE.at(u, porches::STEPS_END);
        steps(
            &mut m,
            foot,
            SITE.at(u, BACK[3]),
            1.4,
            [map::ground(foot), FLOOR],
            Mat::Trim,
        );
    }
    m
});
