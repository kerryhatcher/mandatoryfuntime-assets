//! The tennis courts of Mercer University with their center of 2026, which the golf teams share: eight courts in four pens, the stand
//! of concrete with its bleachers, the board, and the brick house with its lobby, lounges and practice rooms.
//!
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `notes/mercer-tennis-golf-arena.md` in the research cache.

mod courts;
mod house;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::{
        beam,
        stands::{runs, words},
    },
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, drum,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Overstreet Tennis Center and Scheck Golf Performance Center, College Street, Mercer University",
    evidence: &[
        Evidence {
            what: "Courts, fences, stand, car park and walks: place and size",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Light poles, board and trees: place and height; the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Outline of the center, its roofs, patio and roof machines, within about half a metre",
            known: Known::Seen,
            from: "Google's 3D view from straight above, scaled by the courts",
        },
        Evidence {
            what: "Walls of brick, windows, canopy, lantern, signs; lobby, kitchen and patio with their furniture",
            known: Known::Seen,
            from: "Photos on the pages of Mercer's athletics, August 2026",
        },
        Evidence {
            what: "Heights of the center, where each room lies, and the furniture of the rooms that no photo shows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
fn turned(corners: Vec<Vec2>) -> Vec<[f32; 2]> {
    wound(corners.into_iter().map(Into::into).collect())
}

/// The ground before the way in is level with the floor, and nowhere higher than the floor inside.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if (-1019.0..-993.0).contains(&p.x) && (2154.0..2194.5).contains(&p.y) {
        natural.min(house::HOME.floor - 0.06)
    } else {
        natural
    }
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    courts::build(&mut m);
    house::build(&mut m);
    m
});
static ROOMS: LazyLock<Model> = LazyLock::new(|| house::HOME.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(-1003.4, 2166.0),
    open_ground: false,

    cellars: || house::HOME.cellars(),
    doors: || house::HOME.doors(),

    tops: || house::HOME.tops(),

    contents: |s| {
        MODEL.draw(s);
        courts::draw(s);
        house::HOME.draw(s, &ROOMS);
        house::draw(s);
    },
    ground: |s, tile| {
        house::HOME.ground(s, tile);
        courts::paint(s, tile);
    },
};
