//! The Judge Clifford Anderson House, 642 Orange Street: a frame house of 1859 with a tower of three storeys over its
//! front door, a porch to the left of it, and a wing with a gable and a bay window to the right.
//!
//! It faces west over Daisy Park, and stands square to the block. Places are in the block coordinates of the map, and
//! heights are above the lab's floor, 103.0 m above sea level. It can't be walked into. Sources are in
//! `docs/research/judge-anderson-house.md`.

mod front;
mod roof;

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
            outdoors::{handrail, rect, steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0271"],
    address: "642 Orange St",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, tower and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Lower two floors of the front, and colours",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Judge Clifford Anderson House.jpg",
        },
        Evidence {
            what: "Fan and lantern of the porch, house number, letter box, pots by the steps, rails at the sidewalk",
            known: Known::Seen,
            from: "The same photo and that of the county assessor of 2023",
        },
        Evidence {
            what: "Paved yard behind with a round bed in it",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "A greenhouse, a storage building and an outdoor fireplace in the assessor's record are left out: where they stand is not known",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Top of the tower and the gable",
            known: Known::Seen,
            from: "Photos of 1971 in the National Register nomination",
        },
        Evidence {
            what: "Sizes of windows, doors and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and what the low parts behind are",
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
    at: Vec2::new(-660.0, 650.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        campus::draw_walls(s, &TOWER);
        front::draw(s);
        roof::draw(s);
        for [x, z, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(vec2(x, z), r * 0.75), Vec3::new(r, r * 1.05, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &rect([-677.3, 639.0, -667.0, 660.5]), 1);
        s.lay(tile, Mat::Concrete, &rect(WALK), 2);
        s.lay(tile, Mat::Concrete, &YARD, 2);
        s.lay(tile, Mat::Mulch, &BED, 3);
        let edge: Vec<Vec2> = BED[..6].iter().map(|&p| p.into()).collect();
        s.lay_path(tile, Mat::RedPaver, &edge, 0.25, 4);
    },
};

const BOARD: Ink = C(0xdcddd3);
const LAP: Ink = C(0xc6c7bd);
const SMOOTH: Ink = C(0xe6dcc0);
const TAN: Ink = C(0xc3aa86);
const SASH: Ink = C(0x74393a);
const GREEN: Ink = C(0x2d5648);

const FOOT: f32 = 29.4;
const FLOOR: f32 = 32.15;
/// The top of the front porch, where the tower starts.
const LEDGE: f32 = 36.4;
const EAVES: f32 = 40.55;
const TOWER_EAVES: f32 = 44.6;

/// The front walls: behind the porch, of the tower, and of the wing.
const BACK: f32 = -664.9;
const LINE: f32 = -666.6;
const WING: f32 = -666.3;
/// The tower is between these, and the wing runs from the second one to `SOUTH`.
const DOOR: [f32; 2] = [648.3, 651.7];
const MIDDLE: f32 = 650.0;
const NORTH: f32 = 641.9;
const SOUTH: f32 = 657.3;
const EAST: f32 = -653.6;
/// The middle of the wing.
const GABLE: f32 = 654.5;

const PORCH: [f32; 4] = [LINE - 0.2, NORTH, BACK, DOOR[1]];
/// The porch on the south side.
const SIDE: [f32; 4] = [-662.0, SOUTH, -657.8, 661.6];
const WALK: [f32; 4] = [-677.4, MIDDLE - 1.2, -668.4, MIDDLE + 1.2];
/// Flower pots at the foot of the steps.
const POTS: [[f32; 2]; 2] = [[-668.7, 648.2], [-668.7, 651.8]];
/// The paved yard behind, and the bed in it, whose western half has an edge of brick.
const YARD: [[f32; 2]; 6] = [
    [-645.7, 641.4],
    [-645.7, 651.0],
    [-643.4, 652.2],
    [-636.9, 652.2],
    [-624.8, 650.6],
    [-625.4, 641.4],
];
const BED: [[f32; 2]; 11] = [
    [-632.4, 645.7],
    [-634.4, 646.4],
    [-635.8, 647.8],
    [-636.6, 649.6],
    [-636.9, 651.2],
    [-636.9, 652.2],
    [-632.0, 652.4],
    [-626.6, 651.6],
    [-626.4, 648.8],
    [-627.6, 646.6],
    [-630.0, 645.6],
];
const BUSHES: [[f32; 3]; 10] = [
    [-667.7, 642.4, 0.65],
    [-667.7, 643.6, 0.6],
    [-667.7, 644.8, 0.65],
    [-667.7, 646.0, 0.55],
    [-668.6, 652.7, 0.6],
    [-668.7, 653.8, 0.6],
    [-668.7, 654.9, 0.6],
    [-668.5, 656.0, 0.6],
    [-667.9, 657.2, 0.6],
    [-674.0, 643.6, 1.1],
];

fn walls(plan: Vec<[f32; 2]>, foot: f32, top: f32) -> Block {
    Block {
        plan: Cow::Owned(plan),
        foot,
        top,
        wall: BOARD,
        look: Look::Blank,
    }
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    vec![
        walls(rect([BACK, NORTH, -657.4, DOOR[0]]), FOOT, EAVES - 0.1),
        walls(rect([BACK, DOOR[0], EAST, SOUTH]), FOOT, EAVES - 0.1),
        walls(rect([WING, DOOR[1], BACK, SOUTH]), FOOT, EAVES - 0.1),
        walls(
            vec![[WING, 652.6], [-667.4, 653.25], [-667.4, 655.75], [WING, 656.4]],
            FOOT,
            36.0,
        ),
        walls(rect([-657.4, NORTH, EAST, DOOR[0]]), FOOT, 35.6),
        walls(rect([EAST, 641.6, -651.6, SOUTH]), FOOT, 35.75),
        walls(rect([-651.6, 640.9, -645.8, 657.6]), FOOT, 35.7),
    ]
});

static TOWER: LazyLock<Vec<Block>> =
    LazyLock::new(|| vec![walls(rect([LINE, DOOR[0], -663.2, DOOR[1]]), LEDGE, TOWER_EAVES - 0.1)]);

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for plan in [PORCH, SIDE] {
        m.floor(rect(plan), FLOOR, 0.12, Mat::Concrete, Mat::Concrete);
        m.solid(Mat::RedBrick, rect(plan), FOOT, FLOOR - 0.12);
    }
    let ground = |p: Vec2| map::ground(p) - 0.02;
    let (foot, head) = (vec2(PORCH[0] - 1.6, MIDDLE), vec2(PORCH[0] - 0.02, MIDDLE));
    // Leave the rails just shy of the porch, but carry the treads all the way to it.
    steps(
        &mut m,
        foot,
        vec2(PORCH[0], MIDDLE),
        3.0,
        [ground(foot), FLOOR],
        Mat::RedBrick,
    );
    for way in [-1.0, 1.0] {
        let side = Vec2::Y * way * 1.45;
        handrail(&mut m, foot + side, head + side, [ground(foot), FLOOR], Mat::Charcoal);
    }
    // The rails where the walk goes down to the sidewalk.
    for way in [-1.0, 1.0] {
        let side = Vec2::Y * way * 1.15;
        let (low, high) = (vec2(-678.4, MIDDLE) + side, vec2(-676.6, MIDDLE) + side);
        handrail(&mut m, low, high, [ground(low), ground(high)], Mat::Charcoal);
    }
    // The low wall by the sidewalk, with a pier on both sides of the walk.
    for z in [[639.2, MIDDLE - 1.6], [MIDDLE + 1.6, 660.0]] {
        m.solid(Mat::Concrete, rect([-677.9, z[0], -677.6, z[1]]), FOOT, 31.1);
    }
    for z in [MIDDLE - 1.6, MIDDLE + 1.6] {
        m.solid(Mat::Concrete, rect([-678.0, z - 0.3, -677.4, z + 0.3]), FOOT, 31.45);
    }
    m
});

/// `u` is `z` on this face.
fn west(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::NEG_X)
}
/// `u` is `-z` on this face.
fn east(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::X)
}
fn south(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::Z)
}
/// `u` is `-x` on this face.
fn north(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::NEG_Z)
}

#[test]
fn front_treads_close_the_gap_to_the_porch() {
    assert!(MODEL.parts.iter().any(|part| {
        matches!(part.mat, Mat::RedBrick)
            && (part.high - FLOOR).abs() < 0.001
            && [-1.5, 1.5].iter().all(|offset| {
                part.plan
                    .iter()
                    .any(|p| Vec2::from(*p).distance(vec2(PORCH[0], MIDDLE + offset)) < 0.001)
            })
    }));
}
