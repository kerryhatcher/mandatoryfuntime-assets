//! The small park at 573 D.T. Walton Way, between two brick buildings: brick walks that cross at a round bed, big clipped shrubs, old
//! lamps on white posts, a half circle of white posts at the far end, a town map and a guitar on a post by the sidewalk.
//!
//! Places are the map's own. Sources are in `notes/dt-walton-way-509-581.md` in the research cache.

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            outdoors::{self, bench, shrub, up, young_tree},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0473"],
    address: "573 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "Walks, beds, shrubs, lamps, posts, bench, flagpole and the pad of the guitar, to about 0.3 m",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025",
        },
        Evidence {
            what: "The looks of the lamps, the brick edge, the town map, the flagpole and the guitar",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "How high the white posts, the lamps and the flagpole are; and the far end under the trees",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-298.0, 441.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground: paint,
};

const LOT: [[f32; 2]; 8] = [
    [-321.8, 432.0],
    [-321.8, 449.9],
    [-297.5, 449.9],
    [-293.1, 443.7],
    [-294.0, 442.0],
    [-294.0, 440.1],
    [-289.5, 438.3],
    [-285.2, 432.0],
];
/// The brick walks: from the street to the far end, across, the wider place at the north, and the far end.
const WALKS: [[f32; 4]; 4] = [
    [-319.6, 440.1, -294.0, 442.0],
    [-307.5, 433.4, -305.9, 449.4],
    [-308.5, 433.4, -305.4, 435.0],
    [-319.7, 438.2, -317.8, 443.9],
];
/// The round bed where they cross.
const BED: [[f32; 2]; 8] = [
    [-307.5, 440.0],
    [-307.95, 440.5],
    [-307.95, 441.7],
    [-307.5, 442.2],
    [-306.1, 442.2],
    [-305.65, 441.7],
    [-305.65, 440.5],
    [-306.1, 440.0],
];
/// Low green plants by the sidewalk.
const COVER: [&[[f32; 2]]; 2] = [
    &[
        [-293.4, 439.7],
        [-289.6, 438.2],
        [-286.9, 434.4],
        [-288.6, 434.9],
        [-291.0, 437.2],
    ],
    &[
        [-294.5, 442.1],
        [-293.4, 443.7],
        [-295.2, 446.2],
        [-295.9, 444.0],
        [-295.4, 442.5],
    ],
];
/// The brick edge along the sidewalk.
const EDGES: [&[Vec2]; 2] = [
    &[
        Vec2::new(-294.3, 439.95),
        Vec2::new(-289.6, 438.1),
        Vec2::new(-285.2, 432.5),
    ],
    &[
        Vec2::new(-294.4, 442.15),
        Vec2::new(-293.3, 443.7),
        Vec2::new(-297.4, 449.7),
    ],
];
/// Place and size of each big shrub.
const SHRUBS: [[f32; 3]; 20] = [
    [-313.2, 434.4, 1.1],
    [-310.5, 434.3, 1.3],
    [-313.4, 436.9, 1.5],
    [-310.4, 436.7, 1.35],
    [-310.1, 438.8, 1.15],
    [-303.3, 434.2, 1.4],
    [-300.4, 433.9, 1.3],
    [-303.3, 436.6, 1.45],
    [-300.3, 436.8, 1.3],
    [-303.5, 438.7, 1.25],
    [-310.0, 443.5, 1.25],
    [-313.4, 445.3, 1.4],
    [-310.0, 445.6, 1.4],
    [-313.1, 448.3, 1.15],
    [-310.4, 448.4, 1.25],
    [-304.0, 443.6, 1.35],
    [-303.2, 445.6, 1.3],
    [-300.5, 445.2, 1.3],
    [-303.4, 448.4, 1.3],
    [-300.6, 448.4, 1.3],
];
const LAMPS: [Vec2; 6] = [
    Vec2::new(-311.75, 435.3),
    Vec2::new(-301.6, 435.3),
    Vec2::new(-290.7, 437.55),
    Vec2::new(-294.6, 443.4),
    Vec2::new(-311.8, 446.9),
    Vec2::new(-301.6, 446.75),
];
const POSTS: [Vec2; 6] = [
    Vec2::new(-317.7, 435.1),
    Vec2::new(-319.7, 436.7),
    Vec2::new(-320.9, 438.8),
    Vec2::new(-321.4, 441.2),
    Vec2::new(-320.5, 443.6),
    Vec2::new(-319.5, 445.6),
];
const BENCH: Vec2 = Vec2::new(-306.7, 448.75);
const FLAGPOLE: Vec2 = Vec2::new(-294.4, 437.5);
/// The middle of the guitar's pad, and the way that it and the town map look: to the street.
const GUITAR: Vec2 = Vec2::new(-288.6, 438.5);
const TOWN_MAP: Vec2 = Vec2::new(-298.2, 448.2);
const OUT: Vec2 = Vec2::new(0.83, 0.558);
const PLATE: Vec2 = Vec2::new(-296.8, 447.4);
const TREE: Vec2 = Vec2::new(-289.0, 433.6);
const WHITE: Ink = C(0xe6e4da);
const GREEN: Ink = C(0x4f7a6c);
const BLACK: Ink = C(0x222427);

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &LOT, 1);
    for walk in WALKS {
        s.lay(tile, Mat::RedPaver, &outdoors::rect(walk), 2);
    }
    s.lay(tile, Mat::Lawn, &BED, 3);
    for bed in COVER {
        s.lay(tile, Mat::Mulch, bed, 2);
    }
}

fn draw(s: &mut Scene) {
    let brick = C(0x7a4636);
    for line in EDGES {
        for (a, b) in outdoors::pieces(line, 1.5) {
            let along = (b - a).normalize();
            let middle = up((a + b) / 2.0, 0.1);
            block(
                s,
                brick,
                middle,
                Vec3::new(along.x, 0.0, along.y),
                Vec3::new(a.distance(b) + 0.12, 0.6, 0.28),
            );
        }
    }
    for [x, z, r] in SHRUBS {
        shrub(s, Vec2::new(x, z), r, Mat::DarkLeaf);
    }
    // The low plants, in small tufts.
    for (line, count) in [
        ([Vec2::new(-292.8, 439.0), Vec2::new(-287.6, 435.1)], 8),
        ([Vec2::new(-294.3, 443.0), Vec2::new(-295.2, 445.4)], 4),
    ] {
        for i in 0..count {
            let p = line[0].lerp(line[1], (i as f32 + 0.5) / count as f32);
            shrub(
                s,
                p + Vec2::Y * if i % 2 == 0 { 0.25 } else { -0.2 },
                0.42,
                Mat::FreshLeaf,
            );
        }
    }
    young_tree(s, TREE, 4.6, Mat::DarkLeaf);
    for p in LAMPS {
        lamp(s, p);
    }
    for p in POSTS {
        let y = map::ground(p);
        drum(s, WHITE, p.into(), (y - 0.2, 0.11), (y + 0.3, 0.09), 8, 0.0);
        drum(s, WHITE, p.into(), (y + 0.3, 0.06), (y + 2.5, 0.055), 8, 0.0);
        drum(s, WHITE, p.into(), (y + 2.5, 0.09), (y + 2.56, 0.09), 8, 0.0);
    }
    bench(s, BENCH, Vec2::NEG_Y, Mat::Trim);
    let y = map::ground(FLAGPOLE);
    drum(
        s,
        C(0xc9cbc9),
        FLAGPOLE.into(),
        (y - 0.2, 0.045),
        (y + 4.7, 0.03),
        8,
        0.0,
    );
    drum(
        s,
        C(0xc9cbc9),
        FLAGPOLE.into(),
        (y + 4.7, 0.05),
        (y + 4.78, 0.05),
        8,
        0.0,
    );
    town_map(s);
    guitar(s);
}

/// An old lamp: a white post and a green lantern.
fn lamp(s: &mut Scene, p: Vec2) {
    let (at, y): ([f32; 2], f32) = (p.into(), map::ground(p));
    lathe(
        s,
        WHITE,
        at,
        &[
            (y - 0.2, 0.13),
            (y + 0.35, 0.12),
            (y + 0.5, 0.065),
            (y + 2.35, 0.055),
            (y + 2.42, 0.1),
            (y + 2.5, 0.06),
        ],
        10,
        0.0,
    );
    drum(s, GREEN, at, (y + 2.5, 0.12), (y + 2.56, 0.13), 6, 0.0);
    drum(s, M(Mat::SignGlow), at, (y + 2.56, 0.1), (y + 2.92, 0.17), 6, 0.0);
    drum(s, GREEN, at, (y + 2.92, 0.23), (y + 3.12, 0.1), 6, 0.0);
    drum(s, GREEN, at, (y + 3.12, 0.05), (y + 3.26, 0.03), 6, 0.0);
}

/// Facing the street, with its origin on the ground at `p`.
fn facing(p: Vec2) -> Face {
    Face::new(up(p, 0.0), Vec3::new(OUT.x, 0.0, OUT.y))
}

/// The map of the town in its black frame, and a small plate on a stick beside it.
fn town_map(s: &mut Scene) {
    let f = facing(TOWN_MAP);
    for u in [-0.9, 0.9] {
        slab(s, BLACK, f, [u - 0.045, u + 0.045], [-0.3, 2.1], [-0.045, 0.045]);
    }
    slab(s, BLACK, f, [-0.855, 0.855], [0.72, 1.9], [-0.025, 0.025]);
    slab(s, C(0xe8e6de), f, [-0.8, 0.8], [0.77, 1.85], [0.025, 0.032]);
    // No words: only the shapes of the parts of the town.
    poly(
        s,
        C(0xe3cf6c),
        f,
        &[[-0.3, 1.0], [0.6, 1.2], [0.65, 1.6], [0.1, 1.75], [-0.35, 1.4]],
        0.036,
    );
    poly(
        s,
        C(0xd98a4e),
        f,
        &[[-0.65, 0.95], [-0.2, 0.95], [-0.15, 1.2], [-0.5, 1.3]],
        0.04,
    );
    poly(
        s,
        C(0x9bb56f),
        f,
        &[[0.1, 1.3], [0.4, 1.35], [0.4, 1.55], [0.15, 1.55]],
        0.04,
    );
    let f = facing(PLATE);
    slab(s, BLACK, f, [-0.02, 0.02], [-0.2, 0.5], [-0.02, 0.02]);
    disc(s, C(0xaebfbb), f, [0.0, 0.52], 0.17, 0.03);
    disc(
        s,
        C(0xaebfbb),
        Face {
            out: -f.out,
            right: -f.right,
            ..f
        },
        [0.0, 0.52],
        0.17,
        0.0,
    );
}

/// The guitar that stands on a black post on its pad.
fn guitar(s: &mut Scene) {
    let f = facing(GUITAR);
    slab(s, C(0xd2d0c8), f, [-0.65, 0.65], [-0.3, 0.13], [-0.65, 0.65]);
    slab(s, BLACK, f, [-0.2, 0.2], [0.13, 0.16], [-0.2, 0.2]);
    slab(s, BLACK, f, [-0.06, 0.06], [0.16, 0.95], [-0.06, 0.06]);
    let body = C(0x33545c);
    let shape = [
        [-0.1, 0.95],
        [0.1, 0.95],
        [0.21, 1.03],
        [0.22, 1.16],
        [0.15, 1.28],
        [0.19, 1.4],
        [0.18, 1.5],
        [0.09, 1.42],
        [-0.09, 1.42],
        [-0.17, 1.53],
        [-0.2, 1.42],
        [-0.15, 1.28],
        [-0.22, 1.16],
        [-0.21, 1.03],
    ];
    let behind = Face {
        out: -f.out,
        right: -f.right,
        ..f
    };
    // In convex pieces from its middle.
    for i in 0..shape.len() {
        let part = [[0.0, 1.22], shape[i], shape[(i + 1) % shape.len()]];
        prism(s, body, f, &part, [-0.03, 0.03]);
        poly(s, body, behind, &part.map(|[u, v]| [-u, v]), 0.03);
    }
    slab(s, C(0xd9d6cc), f, [-0.1, 0.1], [1.06, 1.34], [0.03, 0.036]);
    slab(s, C(0x5a4632), f, [-0.028, 0.028], [1.3, 1.98], [0.0, 0.045]);
    prism(
        s,
        body,
        f,
        &[[-0.045, 1.98], [0.045, 1.98], [0.07, 2.18], [-0.03, 2.22]],
        [-0.01, 0.035],
    );
}
