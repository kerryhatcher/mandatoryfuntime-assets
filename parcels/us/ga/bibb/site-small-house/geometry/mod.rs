//! The Napier-Small House, 156 Rogers Avenue: a white Greek Revival house of 1846 or 1847 with four fluted columns between
//! square pillars, under a frieze of laurel wreaths. It once faced Vineville Avenue, and was turned to face this street.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into, but its porch can be walked on. Sources are in
//! `docs/research/small-house.md`.

mod outside;
mod portico;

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
    address: "156 Rogers Ave",
    evidence: &[
        Evidence {
            what: "Walls, roofs, the flat deck, chimneys and the wing behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The whole front and its colours",
            known: Known::Seen,
            from: "Photo of 2017 by Carol M. Highsmith, Library of Congress",
        },
        Evidence {
            what: "The left side and the wing behind",
            known: Known::Seen,
            from: "Photos of March 1971 in the National Register nomination",
        },
        Evidence {
            what: "The front garden with its two walks and its fountain",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Sizes of the columns, windows and doors, scaled from the photo of 2017",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The right side, the back wall, the low part and the deck behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The blue sheet over the wing's roof in 2025 and the insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-2722.0, 610.2),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        portico::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        fountain(s);
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(
            tile,
            Mat::Mulch,
            &SITE.outline(&[[-6.0, -9.6], [7.0, -9.6], [2.6, -2.0], [-1.6, -2.0]]),
            1,
        );
        for walk in WALKS {
            s.lay(tile, Mat::Concrete, &SITE.outline(&walk), 2);
        }
    },
};

const PAINT: Paint = Paint {
    trim: C(0xf3f3f0),
    shade: C(0xdddedb),
    shutter: C(0x232b2a),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const ROOF: Ink = C(0x5f6560);
/// The dark green of the porch floor and the steps.
const GREEN: Ink = C(0x2f3d38);

const FOOT: f32 = 50.5;
const FLOOR: f32 = 53.4;
/// Where the walls stop, inside the cornice.
const TOP: f32 = 61.6;

/// The walls: `[u0, v0, u1, v1]`, with the two-storey wing and the low part behind.
const HOUSE: [f32; 4] = [-8.0, 4.3, 8.8, 17.2];
const WING: [f32; 4] = [-7.6, 17.2, 2.5, 24.1];
const LOW: [f32; 4] = [2.5, 17.2, 8.6, 20.6];
const PORCH: [f32; 4] = [-8.1, 0.95, 8.9, 4.3];
const DECK: [f32; 4] = [-4.2, 24.1, 1.6, 28.2];
/// The middle of the front.
const MIDDLE: f32 = 0.4;
/// The brick blocks at both sides of the steps: how far from the middle they begin and end.
const CHEEK: [f32; 2] = [1.23, 2.2];

const WALKS: [[[f32; 2]; 4]; 7] = [
    [[-1.9, -2.2], [2.7, -2.2], [2.7, -0.5], [-1.9, -0.5]],
    [[-5.6, -5.0], [-4.2, -5.0], [-0.3, -2.2], [-1.9, -2.2]],
    [[-6.9, -7.0], [-5.5, -7.0], [-4.2, -5.0], [-5.6, -5.0]],
    [[-8.3, -10.0], [-6.9, -10.0], [-5.5, -7.0], [-6.9, -7.0]],
    [[4.6, -5.0], [6.0, -5.0], [2.7, -2.2], [1.1, -2.2]],
    [[6.1, -7.0], [7.5, -7.0], [6.0, -5.0], [4.6, -5.0]],
    [[7.5, -10.0], [8.9, -10.0], [7.5, -7.0], [6.1, -7.0]],
];
const BUSHES: [[f32; 3]; 8] = [
    [-6.3, 0.2, 0.55],
    [-3.4, 0.2, 0.55],
    [4.1, 0.2, 0.55],
    [5.7, 0.2, 0.55],
    [7.2, 0.2, 0.5],
    [9.4, -1.2, 1.2],
    [-1.6, -4.6, 0.6],
    [2.4, -4.6, 0.6],
];
const FOUNTAIN: [f32; 2] = [0.6, -6.9];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2713.4, 605.2, -122.5));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(HOUSE, TOP), (WING, 60.3), (LOW, 56.6)]
        .map(|(plan, top)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall: WHITE,
            look: Look::Blank,
        })
        .into()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let cheeks = [
        [MIDDLE - CHEEK[1], MIDDLE - CHEEK[0]],
        [MIDDLE + CHEEK[0], MIDDLE + CHEEK[1]],
    ]
    .map(|[a, b]| [a, -0.5, b, PORCH[1]]);
    for plan in [PORCH, cheeks[0], cheeks[1]] {
        m.floor(SITE.plan(plan), FLOOR, 0.1, Mat::Charcoal, Mat::Charcoal);
        m.solid(Mat::RedBrick, SITE.plan(plan), FOOT, FLOOR - 0.1);
    }
    m.solid(Mat::Trim, SITE.plan(DECK), FOOT, 53.0);
    let foot = SITE.at(MIDDLE, -0.5);
    steps(
        &mut m,
        foot,
        SITE.at(MIDDLE, PORCH[1]),
        CHEEK[0] * 2.0,
        [map::ground(foot), FLOOR],
        Mat::Charcoal,
    );
    m
});

fn fountain(s: &mut Scene) {
    let at = SITE.at(FOUNTAIN[0], FOUNTAIN[1]);
    let y = map::ground(at);
    let stone = C(0xb5afa2);
    lathe(
        s,
        stone,
        [at.x, at.y],
        &[(y - 0.3, 1.0), (y + 0.4, 1.0), (y + 0.4, 0.82), (y + 0.3, 0.8)],
        20,
        0.0,
    );
    lathe(
        s,
        M(Mat::Water),
        [at.x, at.y],
        &[(y + 0.31, 0.82), (y + 0.32, 0.0)],
        20,
        0.0,
    );
    lathe(
        s,
        stone,
        [at.x, at.y],
        &[
            (y + 0.3, 0.16),
            (y + 0.8, 0.1),
            (y + 0.92, 0.42),
            (y + 1.0, 0.45),
            (y + 1.0, 0.0),
        ],
        14,
        0.0,
    );
}
