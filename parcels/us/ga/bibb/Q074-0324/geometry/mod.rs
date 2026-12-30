//! 901 Washington Avenue: a grey wooden house of two storeys, bent round the corner of Spring Street and used as an
//! office, with its car park behind it.
//!
//! Its own axes have `u` to the right along the front on Washington Avenue, from the western corner of the eaves, and `v` in
//! from there. Heights are above the lab's floor, 103.0 m above sea level. Nothing shows its inside, so it stays shut.
//! Sources are in `docs/research/washington-ave-901-1044-1083.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, gablets, leaf, pillar, siding, window},
            kit::Model,
            lot::{Edge, Lot},
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0324"],
    address: "901 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, roofs, porch and heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "Car park, its island, drains and lines of kerbs, brick walls at the entry, walk, hedges",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Fronts on both streets: boards, brackets, shutters, windows, gables with louvres, porch, cellar windows",
            known: Known::Seen,
            from: "Photo of the county's blight survey of 2017",
        },
        Evidence {
            what: "Grey boards over a pale cellar wall in the north-east, brick walls",
            known: Known::Seen,
            from: "Google Street View, December 2026",
        },
        Evidence {
            what: "As it is now: grey boards, two doors on the porch under the two windows, four posts with half-round lattice, no shutters in the west and two windows there on each floor, white board",
            known: Known::Seen,
            from: "The owner's photo IMG_7480 of 28 December 2026. Places worked out from the corners of the house, to about 0.3 m. A cypress hides a part of the western side",
        },
        Evidence {
            what: "Windows of the northern side, and the height of the floor of the porch",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-529.0, 320.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.9, 10.0, 14.2]), RIDGE),
            (SITE.plan([10.0, 6.0, 14.2, 14.2]), WING_RIDGE),
            (SITE.plan([0.3, -1.8, 9.6, 1.5]), 30.2),
        ]
    },

    contents: |s| {
        LOT.draw(s);
        MODEL.draw(s);
        draw(s);
    },
    ground: |s, tile| {
        LOT.lay(s, tile);
        s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 4);
    },
};

const BOARDS: Ink = C(0x9b948f);
const LINE: Ink = C(0x7f7974);
const WHITE: Ink = C(0xe8e8e6);
const SHADE: Ink = C(0xc9c9c6);
const BLACK: Ink = C(0x1f2124);
const SHINGLE: Ink = C(0x46484d);
const CELLAR: Ink = C(0xb9b7b2);

const FOOT: f32 = 22.2;
const EAVES: f32 = 33.0;
const RIDGE: f32 = 36.25;
const WING_RIDGE: f32 = 35.75;
/// Where the boards begin.
const SKIRT: f32 = 25.75;
const PORCH: f32 = 25.95;
const LOWER: [f32; 2] = [26.75, 28.5];
const UPPER: [f32; 2] = [30.1, 31.85];
/// The walls: the long part along the west, and the wing to Spring Street.
const MAIN: [f32; 4] = [0.5, 1.5, 9.5, 13.7];
const WING: [f32; 4] = [9.5, 6.6, 13.6, 13.7];
const DECK: [f32; 4] = [0.7, -1.3, 9.2, 1.5];
/// The middle of the steps to the porch, and the two doors.
const STEPS: f32 = 4.9;
const DOORS: [f32; 2] = [2.85, 7.5];
/// The walk, from the steps to the pavement.
const WALK: [f32; 4] = [4.05, -5.2, 5.75, -2.2];
const POSTS: [f32; 4] = [0.85, 3.9, 6.1, 9.05];
const BOARD: [[f32; 2]; 2] = [[-523.6, 329.5], [-522.9, 330.9]];
const MYRTLE: [f32; 2] = [-522.0, 325.4];
const PAINT: Paint = Paint {
    trim: WHITE,
    shade: SHADE,
    shutter: BLACK,
};
const SASH: Sash = Sash {
    panes: [1, 1],
    shutters: true,
    cornice: false,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-530.4, 330.3, -25.0));
/// The wing as seen from Spring Street: `u` to the north, `v` in to the west.
static SIDE: LazyLock<Site> = LazyLock::new(|| {
    let corner = SITE.at(14.1, 6.0);
    Site::new(corner.x, corner.y, -115.0)
});

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Concrete,
            &[
                [-547.6, 298.6],
                [-530.0, 296.2],
                [-515.8, 291.8],
                [-515.3, 294.0],
                [-514.8, 296.4],
                [-514.0, 297.6],
                [-511.9, 297.4],
                [-511.9, 304.2],
                [-513.6, 304.0],
                [-514.7, 303.9],
                [-515.8, 304.3],
                [-516.4, 305.4],
                [-515.7, 310.2],
                [-524.6, 311.5],
                [-527.9, 310.8],
                [-528.5, 307.1],
                [-529.7, 306.1],
                [-534.6, 307.4],
                [-535.9, 311.0],
                [-547.4, 312.6],
            ],
            true,
        ),
        (
            Mat::Mulch,
            &[
                [-515.7, 304.4],
                [-514.7, 304.0],
                [-513.8, 304.2],
                [-513.8, 312.4],
                [-523.8, 313.2],
                [-524.4, 311.5],
                [-515.7, 310.3],
                [-516.3, 305.4],
            ],
            false,
        ),
        (
            Mat::Mulch,
            &[[-515.3, 291.8], [-513.9, 291.6], [-513.9, 297.2], [-514.7, 296.5]],
            false,
        ),
    ],
    lines: &[
        [[-535.6, 297.4], [-534.6, 301.9]],
        [[-532.9, 297.0], [-531.9, 301.5]],
        [[-530.2, 296.6], [-529.2, 301.1]],
        [[-527.5, 296.0], [-526.5, 300.4]],
        [[-524.8, 295.2], [-523.8, 299.7]],
        [[-522.1, 294.3], [-521.1, 298.8]],
        [[-519.4, 293.4], [-518.4, 297.9]],
    ],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-535.7, 309.9],
                [-534.6, 307.4],
                [-529.7, 306.1],
                [-528.5, 307.1],
                [-527.9, 310.8],
            ],
            thick: 0.15,
            high: 0.15,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-515.7, 310.2],
                [-516.4, 305.4],
                [-515.8, 304.3],
                [-514.7, 303.9],
                [-513.6, 304.0],
            ],
            thick: 0.15,
            high: 0.15,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-515.3, 292.0], [-514.8, 296.4], [-514.0, 297.6]],
            thick: 0.15,
            high: 0.15,
        },
        Edge {
            mat: Mat::RedBrick,
            line: &[[-514.5, 304.7], [-514.6, 309.7], [-516.9, 310.7]],
            thick: 0.3,
            high: 0.9,
        },
        Edge {
            mat: Mat::RedBrick,
            line: &[[-514.5, 291.7], [-514.6, 296.0]],
            thick: 0.3,
            high: 0.9,
        },
    ],
    hedges: &[
        (&[[-531.9, 330.8], [-532.6, 333.0], [-532.8, 335.2]], 1.4, 1.45),
        (&[[-529.6, 331.6], [-530.5, 333.4], [-530.8, 335.4]], 1.3, 1.45),
    ],
    shrubs: &[
        ([-524.0, 312.5], 0.85, Mat::DarkLeaf),
        ([-522.8, 315.1], 0.9, Mat::DarkLeaf),
        ([-521.1, 318.0], 1.0, Mat::DarkLeaf),
        ([-521.6, 319.8], 0.9, Mat::DarkLeaf),
        ([-524.4, 320.7], 0.75, Mat::DarkLeaf),
        ([-523.7, 322.9], 0.85, Mat::DarkLeaf),
        ([-522.6, 326.9], 0.5, Mat::DarkLeaf),
        ([-523.9, 328.0], 0.45, Mat::DarkLeaf),
        ([-528.3, 330.1], 0.5, Mat::DarkLeaf),
        ([-527.2, 329.6], 0.45, Mat::DarkLeaf),
    ],
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [u0, v0, u1, v1] = DECK;
    m.floor(SITE.plan(DECK), PORCH, 0.15, Mat::PaintGrey, Mat::Trim);
    m.solid(
        Mat::Stucco,
        SITE.plan([u0 + 0.1, v0 + 0.1, u1 - 0.1, v1]),
        FOOT + 2.0,
        PORCH - 0.16,
    );
    let (foot, head) = (SITE.at(STEPS, v0 - 0.9), SITE.at(STEPS, v0));
    flight(&mut m, foot, head, 1.6, [map::ground(foot), PORCH], Mat::Concrete);
    for line in rails() {
        for w in line.windows(2) {
            m.felt.push(SITE.rail(w[0], w[1], 0.06, [PORCH - 0.4, PORCH + 0.95]));
        }
    }
    for u in POSTS {
        m.felt.push(SITE.post([u, v0 + 0.12], 0.1, [PORCH, 29.3]));
    }
    m
});

/// The rails of the porch, open at the steps.
fn rails() -> [Vec<[f32; 2]>; 2] {
    let ([u0, _, u1, v1], v) = (DECK, DECK[1] + 0.12);
    [
        vec![[u0 + 0.1, v1 - 0.05], [u0 + 0.1, v], [POSTS[1], v]],
        vec![[POSTS[2], v], [u1 - 0.1, v], [u1 - 0.1, v1 - 0.05]],
    ]
}

/// A cellar window, half under the ground.
fn cellar_window(s: &mut Scene, f: Face, u: f32) {
    slab(s, WHITE, f, [u - 0.45, u + 0.45], [24.75, 25.45], [0.0, 0.03]);
    slab(s, C(0x2c3138), f, [u - 0.37, u + 0.37], [24.83, 25.37], [0.0, 0.037]);
}

/// Brackets in a row under the eaves.
fn brackets(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let count = ((b - a) / 0.75).round().max(1.0) as usize;
    for i in 0..=count {
        let u = a + 0.08 + (b - a - 0.16) * i as f32 / count as f32;
        slab(
            s,
            WHITE,
            f,
            [u - 0.05, u + 0.05],
            [EAVES - 0.45, EAVES - 0.1],
            [0.0, 0.2],
        );
        slab(
            s,
            WHITE,
            f,
            [u - 0.05, u + 0.05],
            [EAVES - 0.22, EAVES - 0.1],
            [0.2, 0.4],
        );
    }
}

fn draw(s: &mut Scene) {
    let site = &*SITE;
    let [a, b, c, d] = MAIN;
    let [_, wb, wc, wd] = WING;
    let inks = [BOARDS, LINE, WHITE, CELLAR];
    // Each wall, and the middles of its windows.
    let walls: [(Face, [f32; 2], &[f32], &[f32]); 6] = [
        (site.facing(b), [a, c], &[2.8, 7.25], &[]),
        (site.right(c), [b, wb], &[4.1], &[4.1]),
        (site.facing(wb), [c, wc], &[11.55], &[11.55]),
        (site.right(wc), [wb, wd], &[8.5, 11.8], &[8.5, 11.8]),
        (site.behind(d), [-wc, -a], &[-11.5, -7.0, -2.8], &[-11.5, -7.0, -2.8]),
        (site.left(a), [-d, -b], &[-12.1, -4.55], &[-12.1, -4.55]),
    ];
    for (i, (f, across, upper, lower)) in walls.into_iter().enumerate() {
        // No shutters in the west.
        let sash = Sash {
            shutters: i != 5,
            ..SASH
        };
        slab(s, BOARDS, f, across, [FOOT, EAVES], [-0.2, 0.0]);
        siding(s, inks, f, across, [FOOT, SKIRT, EAVES - 0.1]);
        brackets(s, f, across);
        for &u in upper {
            window(s, &PAINT, f, [u, 0.48], UPPER, sash);
        }
        for &u in lower {
            window(s, &PAINT, f, [u, 0.48], LOWER, sash);
        }
    }
    let front = site.facing(b);
    for (door, beside) in DOORS.into_iter().zip([1.05, -0.95]) {
        leaf(s, front, [door, 0.45], [PORCH, PORCH + 2.05], [WHITE, SHADE]);
        slab(
            s,
            WHITE,
            front,
            [door - 0.58, door + 0.58],
            [PORCH, PORCH + 2.6],
            [0.0, 0.049],
        );
        slab(
            s,
            C(0x2c3138),
            front,
            [door - 0.43, door + 0.43],
            [PORCH + 2.16, PORCH + 2.5],
            [0.0, 0.056],
        );
        // A white plate and a black letter box beside each.
        let u = door + beside;
        slab(
            s,
            WHITE,
            front,
            [u - 0.18, u + 0.18],
            [PORCH + 1.35, PORCH + 1.75],
            [0.0, 0.035],
        );
        slab(
            s,
            BLACK,
            front,
            [u - 0.19, u + 0.19],
            [PORCH + 0.85, PORCH + 1.22],
            [0.0, 0.14],
        );
    }
    for v in [8.5, 11.8] {
        cellar_window(s, site.right(wc), v);
    }
    // White downpipes beside the corners.
    for (f, u) in [
        (site.right(c), b + 0.3),
        (site.right(wc), wb + 0.3),
        (site.facing(wb), c + 0.25),
        (front, a + 0.22),
        (front, c - 0.12),
    ] {
        slab(
            s,
            WHITE,
            f,
            [u - 0.045, u + 0.045],
            [SKIRT - 1.0, EAVES - 0.3],
            [0.05, 0.075],
        );
    }
    let roof = [SHINGLE, WHITE, C(0xc4c4c6)];
    site.level(
        s,
        WHITE,
        &[[0.0, 0.9], [10.0, 0.9], [10.0, 14.2], [0.0, 14.2]],
        EAVES - 0.02,
        false,
    );
    gablets(
        s,
        site,
        roof,
        [0.0, 0.9, 10.0, 14.2],
        [EAVES, 34.5, 34.5, RIDGE],
        [2.4, 12.6],
    );
    let side = &*SIDE;
    side.level(
        s,
        WHITE,
        &[[0.0, 0.0], [8.2, 0.0], [8.2, 4.0], [0.0, 4.0]],
        EAVES - 0.023,
        false,
    );
    gablets(
        s,
        side,
        roof,
        [0.0, 0.0, 8.2, 9.0],
        [EAVES, 34.4, 34.4, WING_RIDGE],
        [1.7, 8.0],
    );
    // White louvres in the two gables that are seen from the streets.
    for (f, u, low, wide) in [
        (site.facing(2.4), 5.0, 34.75, 1.25),
        (side.facing(1.7), 4.1, 34.62, 1.0),
    ] {
        for i in 0..8 {
            let t = i as f32 / 8.0;
            let half = wide * (1.0 - t);
            slab(
                s,
                WHITE,
                f,
                [u - half, u + half],
                [low + 0.95 * t, low + 0.95 * t + 0.07],
                [0.0, 0.05],
            );
        }
    }
    for ([u, v], y) in [([3.4, 7.4], 35.3), ([11.3, 9.4], 35.5)] {
        site.cuboid(
            s,
            C(0xd9d9d6),
            [u - 0.06, u + 0.06],
            [y - 0.4, y + 0.35],
            [v - 0.06, v + 0.06],
        );
    }
    porch(s);
    // The board for names, which is left blank.
    let (p, q) = (Vec2::from(BOARD[0]), Vec2::from(BOARD[1]));
    let along = (q - p).normalize();
    for at in [p, q] {
        s.mat(Mat::Trim)
            .block(outdoors::up(at, 0.6), glam::Vec3::X, glam::Vec3::new(0.09, 1.7, 0.09));
    }
    ink(s, WHITE, |b| {
        b.block(
            outdoors::up((p + q) / 2.0, 0.98),
            glam::Vec3::new(along.x, 0.0, along.y),
            glam::Vec3::new(p.distance(q) - 0.1, 0.7, 0.05),
        )
    });
    outdoors::young_tree(s, MYRTLE.into(), 3.6, Mat::FreshLeaf);
}

/// The half-round of pierced wood under the beam, on both sides of a post, as far as the porch goes.
fn lattice(s: &mut Scene, f: Face, u: f32, [from, to]: [f32; 2]) {
    let at = |turn: f32, r: f32| [u + r * turn.cos(), 29.0 - r * turn.sin()];
    let within = |p: [f32; 2]| p[0] > from && p[0] < to;
    let turn = |i: usize| i as f32 * std::f32::consts::PI / 10.0;
    for r in [0.24, 0.42] {
        for i in 0..10 {
            let (a, b) = (at(turn(i), r), at(turn(i + 1), r));
            if within(a) && within(b) {
                bar(s, WHITE, f, a, b, 0.035, [-0.025, 0.0]);
            }
        }
    }
    for i in (1..10).filter(|&i| i != 5) {
        let (a, b) = (at(turn(i), 0.1), at(turn(i), 0.41));
        if within(b) {
            bar(s, WHITE, f, a, b, 0.022, [-0.02, -0.004]);
        }
    }
}

fn porch(s: &mut Scene) {
    let site = &*SITE;
    let [u0, v0, u1, v1] = DECK;
    for u in POSTS {
        pillar(s, &PAINT, site, [u, v0 + 0.12], [PORCH, 29.0], 0.075);
        lattice(s, site.facing(v0 + 0.1), u, [u0, u1]);
    }
    for line in rails() {
        balusters(s, WHITE, site, &line, PORCH);
    }
    site.cuboid(s, WHITE, [u0, u1], [29.0, 29.3], [v0, v0 + 0.22]);
    for u in [u0, u1 - 0.2] {
        site.cuboid(s, WHITE, [u, u + 0.2], [29.0, 29.3], [v0 + 0.22, v1]);
    }
    site.level(s, WHITE, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], 29.24, false);
    let (low, high) = (29.32, 30.1);
    let (a, b, front) = (u0 - 0.35, u1 + 0.35, v0 - 0.4);
    let paint = [C(0x6d6a66), WHITE];
    site.slope(
        s,
        paint,
        &[
            [a, low, front],
            [b, low, front],
            [b - 1.2, high, v1],
            [a + 1.2, high, v1],
        ],
    );
    site.slope(s, paint, &[[a, low, v1], [a, low, front], [a + 1.2, high, v1]]);
    site.slope(s, paint, &[[b, low, front], [b, low, v1], [b - 1.2, high, v1]]);
}
