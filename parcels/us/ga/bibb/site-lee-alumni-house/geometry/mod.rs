//! The W. G. Lee Alumni House of Mercer University, 1270 Ash Street: a frame house of the late 1800s behind two floors
//! of porches, with turned posts, spindles and lattice, and an eight-sided pavilion at one corner.
//!
//! Its front looks north to Coleman Avenue, so east is on the left from the street. Places are in the block coordinates
//! of the map, and heights are above the lab's floor, 103.0 m above sea level. It can't be walked into, but its lower
//! porch can. Sources are in `docs/research/lee-alumni-house.md`.

mod porch;
mod roof;

mod walls;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, rect, steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "1270 Ash St",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, gables and the corner pavilion",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, porches, colours, iron fence and sign",
            known: Known::Seen,
            from: "Two photos on Wikimedia Commons, W. G. Lee Alumni House.JPG and the one with the sign",
        },
        Evidence {
            what: "Sizes of posts, rails, windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and how far the fence goes",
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
    at: Vec2::new(-991.4, 1615.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        porch::draw(s);
        roof::draw(s);
        grounds(s);
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &rect([-1002.4, 1591.0, -973.5, 1604.0]), 1);
        s.lay(tile, Mat::RedPaver, &rect(WALK), 2);
    },
};

const SIDING: Ink = C(0xb4bdc4);
const LAP: Ink = C(0xa3adb5);
const WHITE: Ink = C(0xeeeeea);
const SHINGLE: Ink = C(0x5c6167);
const DARK: Ink = C(0x4d5257);

const FOOT: f32 = 28.0;
/// The floors of the two porches.
const LOWER: f32 = 29.6;
const UPPER: f32 = 34.55;
/// The eaves of the two porches.
const LOW_EAVES: f32 = 33.05;
const EAVES: f32 = 38.12;
/// The middle of the front.
const MIDDLE: f32 = -991.4;
/// The house, then the lower parts at its sides and back.
const HOUSE: [f32; 4] = [-999.3, 1609.5, -984.3, 1621.0];
const EAST_END: f32 = -979.2;
const WEST_END: f32 = -1003.5;
const SOUTH: f32 = 1623.6;
/// Where the posts of the lower porch stand, and those of the bay in the middle.
const LINE: f32 = 1605.2;
const BAY: f32 = 1604.55;
/// The middle of the pavilion.
const PAVILION: [f32; 2] = [-1000.2, 1607.4];
const LAMP: Vec2 = Vec2::new(MIDDLE + 6.0, 1593.4);
const WALK: [f32; 4] = [MIDDLE - 0.8, 1588.3, MIDDLE + 0.8, 1602.9];

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: [f32; 4], top: f32| Block {
        plan: Cow::Owned(rect(plan)),
        foot: FOOT,
        top,
        wall: SIDING,
        look: Look::Blank,
    };
    vec![
        block(HOUSE, EAVES - 0.1),
        block([HOUSE[2], 1612.0, EAST_END, SOUTH], LOW_EAVES - 0.1),
        block([HOUSE[0], HOUSE[3], HOUSE[2], SOUTH], LOW_EAVES - 0.1),
        block([WEST_END, 1617.0, HOUSE[0], SOUTH], LOW_EAVES - 0.1),
    ]
});

/// The floors of the lower porch.
fn decks() -> Vec<Vec<[f32; 2]>> {
    vec![
        rect([-1001.5, LINE - 0.15, -981.4, HOUSE[1]]),
        rect([MIDDLE - 3.25, BAY - 0.15, MIDDLE + 3.25, LINE - 0.15]),
        rect([HOUSE[2], HOUSE[1], -981.4, 1612.0]),
        rect([-1001.5, HOUSE[1], HOUSE[0], 1617.0]),
        porch::octagon(2.2).to_vec(),
    ]
}

/// Clipped hedges at the foot of the porch, on both sides of the steps.
fn hedges() -> Vec<[f32; 4]> {
    vec![
        [-997.4, 1603.6, -995.0, 1604.5],
        [-994.6, 1603.2, -993.4, 1604.1],
        [-989.4, 1603.2, -988.2, 1604.1],
        [-987.8, 1603.6, -981.2, 1604.5],
    ]
}

/// The iron fence, with a gap for the walk.
static FENCES: LazyLock<[Vec<Vec2>; 2]> = LazyLock::new(|| {
    [
        vec![
            vec2(-1003.9, 1601.0),
            vec2(-1002.0, 1595.0),
            vec2(-1001.2, 1590.9),
            vec2(MIDDLE - 1.0, 1590.9),
        ],
        vec![vec2(MIDDLE + 1.0, 1590.9), vec2(-973.5, 1590.9), vec2(-973.5, 1606.0)],
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let decks = decks();
    // The pavilion's floor is a little lower, where it shares a place with the rest.
    for (i, plan) in decks.into_iter().enumerate() {
        let y = if i == 4 { LOWER - 0.03 } else { LOWER };
        m.floor(plan.clone(), y, 0.12, Mat::Concrete, Mat::RedBrick);
        m.show(Mat::RedBrick, plan, FOOT, y - 0.12);
    }
    let (foot, head) = (vec2(MIDDLE, BAY - 2.0), vec2(MIDDLE, BAY - 0.17));
    steps(
        &mut m,
        foot,
        head,
        3.0,
        [map::ground(foot) - 0.02, LOWER],
        Mat::RedBrick,
    );
    // The sign by the street.
    let at = vec2(-997.0, 1589.6);
    let ground = map::ground(at);
    m.solid(
        Mat::Charcoal,
        rect([at.x - 0.75, at.y - 0.1, at.x + 0.75, at.y + 0.1]),
        ground - 0.1,
        ground + 1.75,
    );
    m.show(
        Mat::Charcoal,
        rect([at.x - 0.85, at.y - 0.16, at.x + 0.85, at.y + 0.16]),
        ground + 1.75,
        ground + 1.87,
    );
    for (text, up) in [("W.G. LEE", 0.98), ("ALUMNI HOUSE", 0.74)] {
        m.sign(
            text,
            Mat::Trim,
            vec2(at.x, at.y - 0.12),
            ground + up,
            Vec2::NEG_Y,
            0.017,
        );
    }
    m
});

fn grounds(s: &mut Scene) {
    for line in FENCES.iter() {
        outdoors::fence(s, line, 0.95, (0.16, 0.025), Mat::Charcoal);
        // Every picket has a flared head, and there are heavier posts at the corners.
        for pair in line.windows(2) {
            let count = (pair[0].distance(pair[1]) / 0.32) as usize;
            for i in 0..=count {
                let p = pair[0].lerp(pair[1], i as f32 / count as f32);
                let y = map::ground(p);
                drum(
                    s,
                    M(Mat::Charcoal),
                    [p.x, p.y],
                    (y + 0.93, 0.02),
                    (y + 1.05, 0.055),
                    5,
                    0.0,
                );
            }
        }
    }
    for x in [MIDDLE - 1.05, MIDDLE + 1.05] {
        let y = map::ground(vec2(x, 1590.9));
        lathe(
            s,
            M(Mat::Charcoal),
            [x, 1590.9],
            &[
                (y, 0.17),
                (y + 1.25, 0.17),
                (y + 1.3, 0.2),
                (y + 1.4, 0.11),
                (y + 1.55, 0.05),
                (y + 1.62, 0.07),
                (y + 1.75, 0.0),
            ],
            6,
            0.0,
        );
    }
    outdoors::lantern(s, LAMP);
    for [x0, z0, x1, z1] in hedges() {
        let count = ((x1 - x0) / 0.6).ceil() as usize;
        for i in 0..count {
            let at = vec2(x0 + (x1 - x0) * (i as f32 + 0.5) / count as f32, (z0 + z1) / 2.0);
            s.mat(Mat::DarkLeaf).tuft(up(at, 0.42), Vec3::new(0.38, 0.45, 0.46));
        }
    }
    let f = north(1589.5);
    let ground = map::ground(vec2(-997.0, 1589.6));
    for (u, v) in [
        ([996.4, 997.6], [0.45, 0.47]),
        ([996.4, 997.6], [1.18, 1.2]),
        ([996.4, 996.42], [0.45, 1.2]),
        ([997.58, 997.6], [0.45, 1.2]),
    ] {
        slab(s, C(0xe06a1f), f, u, v.map(|v| ground + v), [0.0, 0.02]);
    }
    ring(s, C(0xd8d8d4), f, [997.0, ground + 1.47], 0.12, 0.16, [0.0, 0.02]);
}

/// `u` is `-x` on this face.
fn north(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::NEG_Z)
}
fn south(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::Z)
}
/// `u` is `-z` on this face.
fn east(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::X)
}
/// `u` is `z` on this face.
fn west(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::NEG_X)
}
