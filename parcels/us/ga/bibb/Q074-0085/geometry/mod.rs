//! The Slate House, 931 to 945 Walnut Street: a row of four houses of about 1860 under one steep roof of fish-scale
//! shingles, with twelve dormers along each side and three small porches in front.
//!
//! Its own frame has `u` to the right along the front, as seen from the street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. The home at the left, 945, can be
//! walked into; the others can't, but their porches can be walked on. Sources are in `docs/research/slate-house.md`, and
//! newer ones in `notes/walnut-street.md` in the research cache.

mod home945;
mod outside;
mod porches;
mod roof;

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
            house::{Paint, Sash, Site, iron_rail, lantern, leaf, pillar, window},
            kit::Model,
            outdoors::{steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0085", "Q074-0084", "Q074-0083", "Q074-0082"],
    address: "931-945 Walnut St",
    evidence: &[
        Evidence {
            what: "Walls, roof, dormers, porch roofs and floors, and the steps in the middle and at the left",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Colours of the boards, stucco, trim and shingles, brick steps, lattice, bench, pots, hedge, round medallion in the wall at 931",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons of 2014, a listing of 945 of 2025 and the papers of a planning case of 2026, looked at only",
        },
        Evidence {
            what: "Front and both ends",
            known: Known::Seen,
            from: "Photos of 1959 and 1972 in the National Register nomination",
        },
        Evidence {
            what: "The back's dormers are flat-topped",
            known: Known::Seen,
            from: "The nomination's text, and the aerial photo",
        },
        Evidence {
            what: "Windows and doors of the low part behind, and the back fences and decks, which are left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the steps at the right, which trees hide",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside of 945: hall with the stair and painted walls, parlour, dining room, room with boarded walls behind it, kitchen with a brick floor, a bedroom with bookshelves, and how those downstairs join",
            known: Known::Seen,
            from: "Listing of 945 of 2025, looked at only",
        },
        Evidence {
            what: "Sizes of the rooms of 945, the rest of its upper floor, and the stoops at the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The flat below 945 and the insides of 931, 937 and 939, of which no picture was found, are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-585.0, -236.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || campus::tops(&BLOCKS).into_iter().chain(HOME.tops()).collect(),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        outside::draw(s);
        roof::draw(s);
        porches::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
        HOME.draw(s, &HOME_MODEL);
        home945::dormers(s);
    },
    ground: |s, tile| {
        HOME.ground(s, tile);
        s.lay(tile, Mat::RedPaver, &SITE.plan(DRIVE), 2);
        for path in PATHS {
            s.lay(tile, Mat::RedPaver, &SITE.plan(path), 2);
        }
    },
};

const PAINT: Paint = Paint {
    trim: C(0xece4d2),
    shade: C(0xd2c9b6),
    shutter: C(0x232d2a),
};
const WHITE: Ink = PAINT.trim;
const SHADE: Ink = PAINT.shade;
const WALL: Ink = C(0xd6a79c);
const LINE: Ink = C(0xb98d83);
const STUCCO: Ink = C(0xc58478);

const FOOT: f32 = 5.4;
const FLOOR: f32 = 9.2;
/// Where the boards start above the stucco, and the wall ends under the cornice.
const BOARDS: f32 = 9.05;
const EAVES: f32 = 12.9;

/// The walls: `[u0, v0, u1, v1]`, and the low part along the back.
const HOUSE: [f32; 4] = [-16.4, 0.3, 12.5, 12.3];
/// Where 945, the home at the left, ends and the other three begin.
const PARTY: f32 = HOUSE[0] + 3.0 * BAY;
/// The pink drive beside 945.
const DRIVE: [f32; 4] = [-20.0, -10.5, -17.3, -1.0];
const LOW: [f32; 4] = [-16.4, 12.3, 12.5, 15.5];
/// Each house has three windows' width. A bay is one of them.
const BAYS: usize = 12;
const BAY: f32 = (HOUSE[2] - HOUSE[0]) / BAYS as f32;
/// The floors of the three porches, from left to right.
const DECKS: [[f32; 4]; 3] = [
    [-16.4, -1.75, -13.9, 0.3],
    [-5.2, -1.75, 0.9, 0.3],
    [9.95, -1.75, 12.5, 0.3],
];
const PATHS: [[f32; 4]; 3] = [
    [-5.2, -9.2, 0.9, -3.95],
    [-16.4, -6.2, -14.4, -3.7],
    [-14.4, -6.2, -5.2, -5.35],
];
const BUSHES: [[f32; 3]; 9] = [
    [-12.5, -5.9, 0.4],
    [-11.3, -5.9, 0.4],
    [-10.1, -5.9, 0.4],
    [-8.9, -5.9, 0.4],
    [3.0, -5.9, 0.4],
    [4.2, -5.9, 0.4],
    [5.4, -5.9, 0.4],
    [6.6, -5.9, 0.4],
    [-2.15, -3.1, 0.45],
];

/// The middle of a bay, counted from the left.
fn bay(i: usize) -> f32 {
    HOUSE[0] + (i as f32 + 0.5) * BAY
}

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-582.5, -228.0, 0.0));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(HOUSE, EAVES), (LOW, 12.45)]
        .map(|([_, a, b, c], top)| ([PARTY, a, b, c], top))
        .map(|(plan, top)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall: WALL,
            look: Look::Blank,
        })
        .into()
});

pub use home945::HOME;
static HOME_MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for deck in DECKS {
        m.floor(SITE.plan(deck), FLOOR, 0.12, Mat::Concrete, Mat::Trim);
        m.solid(Mat::GreyBrick, SITE.plan(deck), FOOT, FLOOR - 0.12);
    }
    // The steps to the middle porch are in two flights with a bush between them.
    for (u, far, wide) in [(-3.8, -4.0, 2.4), (-0.65, -4.0, 1.9), (-15.3, -3.75, 1.5)] {
        let foot = SITE.at(u, far);
        steps(
            &mut m,
            foot,
            SITE.at(u, DECKS[0][1]),
            wide,
            [map::ground(foot), FLOOR],
            Mat::RedBrick,
        );
    }
    // A long flight comes up from the street at the right, to a landing.
    let (u, landing) = (porches::RIGHT_STEPS, [-5.2, -4.2]);
    let foot = SITE.at(u, -8.8);
    steps(
        &mut m,
        foot,
        SITE.at(u, landing[0]),
        1.7,
        [map::ground(foot), porches::LANDING],
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([u - 0.85, landing[0], u + 0.85, landing[1]]),
        porches::LANDING,
        0.1,
        Mat::RedPaver,
        Mat::Concrete,
    );
    m.solid(
        Mat::RedBrick,
        SITE.plan([u - 0.85, landing[0], u + 0.85, landing[1]]),
        FOOT,
        porches::LANDING - 0.1,
    );
    steps(
        &mut m,
        SITE.at(u, landing[1]),
        SITE.at(u, DECKS[2][1]),
        1.7,
        [porches::LANDING, FLOOR],
        Mat::RedBrick,
    );
    // A stoop behind each of the other three homes.
    for u in outside::BACK_DOORS {
        let deck = [u - 0.75, LOW[3], u + 0.75, LOW[3] + 1.4];
        m.floor(SITE.plan(deck), FLOOR, 0.12, Mat::Pine, Mat::Bark);
        m.solid(Mat::Bark, SITE.plan(deck), FOOT, FLOOR - 0.12);
        let foot = SITE.at(u, LOW[3] + 4.2);
        steps(
            &mut m,
            foot,
            SITE.at(u, deck[3]),
            1.3,
            [map::ground(foot), FLOOR],
            Mat::Pine,
        );
    }
    // The wall that holds back the yard above the sunken court.
    for u in porches::COURT {
        m.solid(Mat::Concrete, SITE.plan([u[0], -5.12, u[1], -4.9]), FOOT, 7.95);
    }
    m
});
