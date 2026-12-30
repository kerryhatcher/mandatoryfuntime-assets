//! The Ambrose Baber House, 577 to 587 Walnut Street: a doctor's house of 1830, later a hospital. It has five bays
//! under a wide pediment, a small porch of the 1920s, and wings to the west and behind.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/ambrose-baber-house.md`.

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
    numbers: &[],
    address: "577 Walnut St",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, pediment, chimneys and the parts behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front of the house and of the west wing, and colours",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons, Ambrose Baber House.JPG",
        },
        Evidence {
            what: "Cornice and east side",
            known: Known::Seen,
            from: "Historic American Buildings Survey, GA-190, 1936",
        },
        Evidence {
            what: "Light grey roof, which was green in the photo of the front",
            known: Known::Seen,
            from: "County aerial photo, 2025",
        },
        Evidence {
            what: "Windows and doors of the back, the west end, and the wing behind",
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
    at: Vec2::new(66.0, -234.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        roof::draw(s);
        for [x, z, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(vec2(x, z), r * 0.75), Vec3::new(r, r * 0.95, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &rect([44.6, -227.0, 78.0, -218.6]), 1);
        s.lay(tile, Mat::RedPaver, &rect([44.6, -218.6, 78.0, -216.3]), 1);
        for walk in WALKS {
            s.lay(tile, Mat::Concrete, &rect(walk), 2);
        }
    },
};

const PINK: Ink = C(0xe6cbbb);
const FAINT: Ink = C(0xd6b9a8);
const WHITE: Ink = C(0xe9e5da);
const SHUTTER: Ink = C(0x9aaab5);
const FOOT: f32 = -4.5;

/// The house itself, its west wing, and the wing behind.
const WEST: f32 = 57.8;
const EAST: f32 = 75.4;
const FRONT: f32 = -226.9;
const BACK: f32 = -239.6;
const MIDDLE: f32 = 66.6;
const WING: [f32; 4] = [45.3, -239.0, WEST, -227.05];
const REAR: [f32; 4] = [61.8, -256.6, 74.7, BACK];
/// The middle three bays stand a little forward.
const BAY: f32 = 5.42;
const FORWARD: f32 = FRONT + 0.14;
const EAVES: f32 = 8.85;
const LOW_EAVES: f32 = 3.85;
const REAR_EAVES: f32 = 7.05;
/// The floor inside the doors.
const SILL: f32 = -1.05;
const WING_DOOR: f32 = 51.7;
const PORCH: f32 = -224.95;

const WALKS: [[f32; 4]; 2] = [
    [MIDDLE - 1.25, -224.0, MIDDLE + 1.25, -218.0],
    [WING_DOOR - 1.2, -226.4, WING_DOOR + 1.2, -218.0],
];
const BUSHES: [[f32; 3]; 9] = [
    [63.2, -224.4, 0.95],
    [70.0, -224.4, 0.95],
    [60.0, -224.9, 0.5],
    [73.6, -224.8, 0.45],
    [54.3, -225.0, 0.8],
    [55.5, -224.9, 0.8],
    [56.7, -225.0, 0.8],
    [49.2, -224.8, 0.85],
    [74.8, -222.4, 0.6],
];

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: Vec<[f32; 2]>, top: f32| Block {
        plan: Cow::Owned(plan),
        foot: FOOT,
        top,
        wall: PINK,
        look: Look::Blank,
    };
    vec![
        block(rect([WEST, BACK, EAST, FRONT]), EAVES - 0.1),
        block(rect([MIDDLE - BAY, FRONT, MIDDLE + BAY, FORWARD]), EAVES - 0.1),
        block(rect(WING), LOW_EAVES - 0.1),
        block(rect(REAR), REAR_EAVES - 0.1),
        block(rect([61.6, -260.4, 75.0, REAR[1]]), 3.6),
        block(
            vec![
                [58.0, BACK],
                [58.1, -242.3],
                [53.7, -246.8],
                [55.9, -248.9],
                [REAR[0], -243.2],
                [REAR[0], BACK],
            ],
            5.5,
        ),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let mat = Mat::Concrete;
    let ground = |p: Vec2| map::ground(p) - 0.02;
    // The landings, with the steps down to the walks.
    for (x, half, edge) in [(MIDDLE, 2.45, PORCH), (WING_DOOR, 1.25, FRONT + 0.75)] {
        m.floor(rect([x - half, FRONT, x + half, edge]), SILL, 0.12, mat, mat);
        m.show(mat, rect([x - half, FRONT, x + half, edge]), FOOT + 1.0, SILL - 0.12);
        let (foot, head) = (vec2(x, edge + 1.25), vec2(x, edge - 0.02));
        steps(&mut m, foot, head, 2.4, [ground(foot), SILL], mat);
        for way in [-1.0, 1.0] {
            let side = Vec2::X * way * 1.16;
            handrail(&mut m, foot + side, head + side, [ground(foot), SILL], Mat::Charcoal);
        }
        // And those at the bank, down to the street.
        let (foot, head) = (vec2(x, -217.7), vec2(x, -220.0));
        steps(&mut m, foot, head, 2.4, [ground(foot), ground(head) + 0.05], mat);
        for way in [-1.0, 1.0] {
            let side = Vec2::X * way * 1.16;
            handrail(
                &mut m,
                foot + side,
                head + side,
                [ground(foot), ground(head) + 0.05],
                Mat::Charcoal,
            );
        }
    }
    m
});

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
fn north(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::NEG_Z)
}

/// A sash window with six panes over six.
fn window(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2], shutters: bool) {
    let half = 0.55;
    slab(s, WHITE, f, [u - half, u + half], [foot, top], [0.0, 0.03]);
    let middle = (foot + top) / 2.0;
    for [low, high] in [[foot + 0.06, middle - 0.03], [middle + 0.03, top - 0.06]] {
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - half + 0.07, u + half - 0.07],
            [low, high],
            0.04,
        );
        for t in [-0.16, 0.16] {
            slab(s, WHITE, f, [u + t - 0.012, u + t + 0.012], [low, high], [0.04, 0.055]);
        }
        slab(
            s,
            WHITE,
            f,
            [u - half + 0.07, u + half - 0.07],
            [(low + high) / 2.0 - 0.012, (low + high) / 2.0 + 0.012],
            [0.04, 0.055],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [foot - 0.1, foot],
        [0.0, 0.08],
    );
    if shutters {
        for way in [-1.0, 1.0] {
            let at = u + way * (half + 0.23);
            slab(s, SHUTTER, f, [at - 0.21, at + 0.21], [foot, top], [0.0, 0.045]);
            for [low, high] in [[foot + 0.08, middle - 0.05], [middle + 0.05, top - 0.08]] {
                slab(s, C(0x84949f), f, [at - 0.15, at + 0.15], [low, high], [0.045, 0.055]);
            }
        }
    }
}
