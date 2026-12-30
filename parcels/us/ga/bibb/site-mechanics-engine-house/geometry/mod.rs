//! The Mechanics Engine House No. 4, 950 Third Street: a brick firehouse of about 1870 with a tower to dry the hoses and a
//! big arched door for the engine. It stands on an island between Third, Arch and Oglethorpe Streets.
//!
//! Its own frame has `u` to the right along the front, as seen from Third Street, and `v` in from the street. Heights are
//! above the lab's floor, 103.0 m above sea level. It can't be walked into. Sources are in
//! `docs/research/mechanics-engine-house.md`.

mod front;
mod sides;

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
    address: "950 Third St",
    evidence: &[
        Evidence {
            what: "Walls, tower, roofs and the wing behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "All four sides: doors, windows, arches, corbels and the round opening in the tower",
            known: Known::Seen,
            from: "Photos of about 1990 in the National Register nomination",
        },
        Evidence {
            what: "Solar panels on the wing, the dark shingles and the drive in front",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Sizes of the doors and windows, scaled from the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The colour of the doors, and what has changed since 1990. The chimney is left out: the survey does not find it",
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
    at: Vec2::new(256.0, 1043.2),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        sides::draw(s);
        for [u, v, r] in BUSHES {
            s.mat(Mat::FreshLeaf)
                .tuft(up(SITE.at(u, v), r * 0.7), Vec3::new(r, r * 1.1, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        for lawn in [&LAWNS[0][..], &LAWNS[1][..]] {
            s.lay(tile, Mat::Lawn, lawn, 1);
        }
        s.lay(tile, Mat::Concrete, &SITE.plan(DRIVE), 2);
    },
};

const PAINT: Paint = Paint {
    trim: C(0xece7da),
    shade: C(0xcfc8b8),
    shutter: C(0x2a2f2e),
};
const WHITE: Ink = PAINT.trim;
const BRICK: Ink = M(Mat::RedBrick);
/// Brick that is set back, and so a little darker.
const RECESS: Ink = C(0x6b3530);
const DOOR: Ink = C(0x26352d);

const FOOT: f32 = 2.0;
/// The band of corbels between the two floors.
const BAND: [f32; 2] = [7.2, 7.75];
const EAVES: f32 = 12.3;
/// The ridge: how far across, and its height.
const RIDGE: [f32; 2] = [-0.05, 13.8];

/// The walls: `[u0, v0, u1, v1]`.
const HOUSE: [f32; 4] = [-4.5, 0.0, 4.4, 16.6];
const TOWER: [f32; 4] = [-4.95, -0.65, -2.3, 2.6];
const WING: [f32; 4] = [-4.5, 16.6, 4.3, 23.7];
const DRIVE: [f32; 4] = [-6.0, -14.5, 6.5, -0.65];
/// The grass of the island, before the drive and along the left side, in block coordinates.
const LAWNS: [[[f32; 2]; 6]; 2] = [
    [
        [212.0, 1040.0],
        [217.0, 1037.0],
        [232.0, 1037.0],
        [234.5, 1054.0],
        [213.0, 1061.0],
        [210.0, 1055.0],
    ],
    [
        [244.0, 1036.0],
        [254.0, 1035.3],
        [265.0, 1034.5],
        [262.0, 1037.0],
        [254.0, 1038.5],
        [246.0, 1040.3],
    ],
];
const BUSHES: [[f32; 3]; 3] = [[-3.0, 25.1, 0.8], [-0.6, 25.2, 0.9], [1.4, 25.1, 0.7]];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(246.9, 1045.4, 76.5));

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    [(HOUSE, EAVES), (TOWER, 15.1), (WING, 7.0)]
        .map(|(plan, top)| Block {
            plan: Cow::Owned(SITE.plan(plan)),
            foot: FOOT,
            top,
            wall: BRICK,
            look: Look::Blank,
        })
        .into()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    // A few steps up to a landing at the side door of the wing.
    let (edge, v) = (WING[0] - 0.85, sides::WING_DOOR);
    let foot = SITE.at(edge - 0.85, v);
    steps(
        &mut m,
        foot,
        SITE.at(edge, v),
        1.42,
        [map::ground(foot), sides::WING_SILL],
        Mat::Concrete,
    );
    let landing = SITE.plan([edge, v - 0.71, WING[0], v + 0.71]);
    m.floor(landing.clone(), sides::WING_SILL, 0.1, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::RedBrick, landing, FOOT, sides::WING_SILL - 0.1);
    m
});

/// A window with a round head: the middle and half its width, its sill and where the arch springs. `panes` is how many
/// there are across.
fn round_window(s: &mut Scene, f: Face, [u, half]: [f32; 2], [sill, spring]: [f32; 2], panes: usize) {
    let shape = |w: f32, foot: f32| {
        arch(u, w, spring, w, 14)
            .into_iter()
            .chain([[u + w, foot], [u - w, foot]])
            .collect::<Vec<_>>()
    };
    poly(s, WHITE, f, &shape(half + 0.09, sill), 0.03);
    poly(s, M(Mat::Glass), f, &shape(half, sill + 0.09), 0.036);
    let bar_at = |s: &mut Scene, u: [f32; 2], y: [f32; 2]| slab(s, WHITE, f, u, y, [0.036, 0.055]);
    for i in 1..panes {
        let x = u - half + half * 2.0 * i as f32 / panes as f32;
        bar_at(s, [x - 0.016, x + 0.016], [sill + 0.09, spring]);
    }
    bar_at(s, [u - half, u + half], [spring - 0.03, spring + 0.03]);
    let middle = (sill + spring) / 2.0 + 0.05;
    bar_at(s, [u - half, u + half], [middle - 0.03, middle + 0.03]);
    for way in [-0.6f32, 0.0, 0.6] {
        bar(
            s,
            WHITE,
            f,
            [u, spring],
            [u + way.sin() * half * 0.97, spring + way.cos() * half * 0.97],
            0.03,
            [0.036, 0.05],
        );
    }
    slab(
        s,
        BRICK,
        f,
        [u - half - 0.2, u + half + 0.2],
        [sill - 0.12, sill],
        [0.0, 0.09],
    );
}

/// A round-headed panel of brick that is set back, with a raised edge round its head.
fn blind_arch(s: &mut Scene, f: Face, [u, half]: [f32; 2], [foot, spring]: [f32; 2]) {
    let shape: Vec<_> = arch(u, half, spring, half, 14)
        .into_iter()
        .chain([[u + half, foot], [u - half, foot]])
        .collect();
    poly(s, RECESS, f, &shape, 0.022);
    band(
        s,
        BRICK,
        f,
        &arch(u, half, spring, half, 14),
        &arch(u, half + 0.13, spring, half + 0.13, 14),
        [0.0, 0.05],
    );
}

/// A band of brick with a row of corbels under it.
fn corbels(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    let tall = high - low;
    slab(
        s,
        BRICK,
        f,
        [a, b],
        [high - tall * 0.45, high - tall * 0.2],
        [0.0, 0.08],
    );
    slab(s, BRICK, f, [a, b], [high - tall * 0.2, high], [0.0, 0.14]);
    let count = ((b - a) / 0.3).round().max(1.0) as usize;
    let every = (b - a) / count as f32;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * every;
        slab(
            s,
            BRICK,
            f,
            [u - 0.075, u + 0.075],
            [low, high - tall * 0.45],
            [0.0, 0.075],
        );
    }
}
