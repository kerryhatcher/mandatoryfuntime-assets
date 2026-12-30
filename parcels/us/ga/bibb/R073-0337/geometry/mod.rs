//! 427 to 475 Poplar Street: a parking deck of 3½ turns, with a row of shops before it on the street.
//!
//! Its own axes have `u` to the east along Poplar Street from the alley, and `v` in from the street to the north.
//! Heights are above the lab's floor, 103.0 m above sea level. The deck can be walked from the street to its top, and
//! one of the shops, a lounge with live music, can be gone into. Sources are in `docs/research/poplar-st-427-475.md`.

mod deck;
mod front;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*, poplar_parks::beam},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0337"],
    address: "427-475 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the slopes of the top level, the wall down its middle, the stair tower, stalls and light poles",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: gable, bands, openings with rails, arched entrance, canopy, awnings and shop fronts",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 15 August 2023, with sizes scaled from its width",
        },
        Evidence {
            what: "The lower levels: the ramps go on down as they do on top, 3.5 m a turn, which meets the ground at both ends",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The lounge: its black walls and red band, sofas, white tables, tall tables, red stools, screens and pictures",
            known: Known::Seen,
            from: "Photo of Serenity Entertainment Complex at visitmacon.org",
        },
        Evidence {
            what: "The shape of the lounge, its entrance hall with red walls, and where the stage is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides of the deck, and its entrance from the drive",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(309.0, 262.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(306.0, 293.0),
    open_ground: false,

    cellars: || vec![(SITE.plan([0.28, 0.28, EAST - 0.28, NORTH - 0.28]), FLOOR)],
    doors: front::doors,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, EAST, SHOPS]), 6.2),
            (SITE.plan([0.0, SHOPS, EAST, NORTH]), 5.0),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        deck::draw(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -6.0;
const FLOOR: f32 = -5.08;
const EAST: f32 = 38.6;
/// How deep the shops are, with two level decks over them; and the whole.
const SHOPS: f32 = 15.3;
const NORTH: f32 = 63.1;

const BRICK: Ink = C(0x83503d);
const DARK_BRICK: Ink = C(0x64392c);
const TAN: Ink = C(0xbca87a);
const CREAM: Ink = C(0xcac0a4);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(290.2, 300.0, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    deck::build(&mut m);
    front::build(&mut m);

    m
});

/// Something solid over the plan `[u0, v0, u1, v1]`, between two heights.
fn firm(m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, SITE.plan(plan), low, high);
}

/// A direction on the map from one in the building's own axes.
fn turn(d: Vec2) -> Vec2 {
    SITE.0.u * d.x + SITE.0.v * d.y
}
