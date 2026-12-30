//! 996 High Street: a wooden house of about 1890 at the corner of Orange Street, with a porch round its corner, a dormer
//! with diamond panes, and two great chimneys whose brick shows in the wall. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, so to the west, and `v`
//! in from it. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-996.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Site, balusters, flight, leaf, pillar, siding},
            kit::Model,
            lot::{Edge, Lot},
            outdoors::{lantern, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0656"],
    address: "996 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs, porch and chimneys, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Boards, windows, dormer, chimneys, porch with its posts, side door, steps, beds, palms and lamp",
            known: Known::Seen,
            from: "Google Street View, November 2017 and June 2023, from High and Orange Streets",
        },
        Evidence {
            what: "Walks, fence, patio and the deck behind",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Windows of the eastern side and the back, the back door, and the step at the front walk",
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
    at: Vec2::new(-668.0, 556.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([MAIN[0], MAIN[1], BAY[2], MAIN[3]]), 44.2),
            (SITE.plan(PORCH), 37.2),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| LOT.lay(s, tile),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-664.1, 544.3, 180.0));

const TRIM: Ink = C(0xf0eee7);
const SHADE: Ink = C(0xc6c3b8);
const SASH: Ink = C(0x23262a);
const ROOF: Ink = C(0x686c70);
const BRICK: Ink = C(0x9a4f3a);
const POT: Ink = C(0xb08263);
const BOARDS: [Ink; 4] = [C(0xcdc9b8), C(0xaeaa9a), TRIM, M(Mat::RedBrick)];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SASH,
};

const MAIN: [f32; 4] = [-1.15, 4.2, 6.5, 23.2];
/// The part under the gable to Orange Street, and the part behind it.
const BAY: [f32; 4] = [6.5, 9.2, 8.0, 14.6];
const REAR: [f32; 4] = [6.5, 14.6, 7.8, 23.2];
const PORCH: [f32; 4] = [-1.5, 0.1, 8.3, 4.2];
const ARM: [f32; 4] = [6.5, 4.2, 8.3, 9.2];
/// Below the lowest ground at the house, which falls away to the east.
const FOOT: f32 = 30.8;
const FLOOR: f32 = 33.25;
const EAVES: f32 = 41.05;
/// The posts along the front, `v` of their middle, and those along the west.
const POSTS: [f32; 4] = [-1.25, 1.85, 4.95, 8.05];
const EDGE: f32 = 0.35;
const SIDE: [f32; 4] = [EDGE, 3.2, 6.1, 8.95];
/// The steps to the side door, `v` of their middle.
const STEPS: f32 = 8.1;
const DECK: [f32; 4] = [-1.7, 23.2, 6.9, 26.4];
/// Middle of the steps from the deck to the patio.
const DOWN: f32 = 24.4;
/// `[v, u]` of the two chimneys.
const FIRST: [f32; 2] = [7.1, 6.3];
const SECOND: [f32; 2] = [11.9, 7.75];
/// Each palm and its height, and the lamp at the pavement.
const PALMS: [(Vec2, f32); 2] = [(Vec2::new(-673.5, 543.5), 5.9), (Vec2::new(-675.5, 555.7), 6.6)];
const LAMP: Vec2 = Vec2::new(-678.3, 547.6);

/// In the block coordinates of the map.
static LOT: Lot = Lot {
    ground: &[
        (
            Mat::RedPaver,
            &[[-678.0, 551.7], [-673.4, 551.7], [-673.4, 553.3], [-678.0, 553.3]],
            true,
        ),
        (
            Mat::Mulch,
            &[
                [-666.1, 544.4],
                [-666.1, 542.9],
                [-672.0, 542.7],
                [-674.1, 542.8],
                [-674.4, 544.2],
                [-673.5, 545.4],
                [-673.5, 551.6],
                [-672.4, 551.6],
                [-672.4, 544.4],
            ],
            false,
        ),
        (
            Mat::Paver,
            &[
                [-677.7, 558.4],
                [-671.9, 558.4],
                [-671.9, 567.5],
                [-671.0, 567.5],
                [-671.0, 570.3],
                [-677.7, 570.3],
            ],
            true,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::RedBrick,
            line: &[
                [-666.1, 544.3],
                [-666.1, 542.9],
                [-672.0, 542.7],
                [-673.4, 542.4],
                [-674.2, 542.8],
                [-674.4, 544.1],
                [-673.6, 545.4],
                [-673.5, 551.4],
            ],
            thick: 0.2,
            high: 0.22,
        },
        Edge {
            mat: Mat::Pine,
            line: &[[-672.15, 558.3], [-677.8, 558.3], [-677.8, 570.4], [-671.1, 570.6]],
            thick: 0.1,
            high: 1.7,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-667.4, 543.7], 0.47, Mat::DarkLeaf),
        ([-668.6, 543.6], 0.47, Mat::DarkLeaf),
        ([-669.8, 543.6], 0.47, Mat::DarkLeaf),
        ([-671.0, 543.6], 0.47, Mat::DarkLeaf),
        ([-672.9, 545.6], 0.47, Mat::DarkLeaf),
        ([-672.9, 547.0], 0.47, Mat::DarkLeaf),
        ([-672.9, 548.3], 0.47, Mat::DarkLeaf),
        ([-672.9, 549.5], 0.47, Mat::DarkLeaf),
        ([-672.9, 550.7], 0.47, Mat::DarkLeaf),
    ],
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [MAIN, BAY, REAR] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    let [u0, v0, u1, v1] = PORCH;
    for (r, base) in [
        (PORCH, [u0 + 0.06, v0 + 0.06, u1 - 0.06, v1]),
        (ARM, [ARM[0], v1, u1 - 0.06, ARM[3]]),
    ] {
        m.floor(SITE.plan(r), FLOOR, 0.16, Mat::Slate, Mat::Pine);
        m.solid(Mat::Trim, SITE.plan(base), FOOT, FLOOR - 0.15);
    }
    // Two steps of brick between the walk and the side door, with a low wall beside them.
    let (foot, head) = (SITE.at(u1 + 1.1, STEPS), SITE.at(u1, STEPS));
    flight(&mut m, foot, head, 1.5, [map::ground(foot), FLOOR], Mat::RedBrick);
    m.solid(
        Mat::RedBrick,
        SITE.plan([u1 + 0.001, STEPS + 0.76, u1 + 1.0, STEPS + 1.05]),
        FOOT,
        FLOOR + 0.05,
    );
    let (foot, head) = (SITE.at(0.9, v0 - 0.7), SITE.at(0.9, v0));
    flight(&mut m, foot, head, 1.8, [map::ground(foot), FLOOR], Mat::RedBrick);
    // The deck.
    m.floor(SITE.plan(DECK), FLOOR - 0.05, 0.2, Mat::Pine, Mat::Pine);
    let (foot, head) = (SITE.at(DECK[2] + 0.9, DOWN), SITE.at(DECK[2], DOWN));
    flight(&mut m, foot, head, 1.2, [map::ground(foot), FLOOR - 0.05], Mat::Pine);
    m
});

/// The railing of the deck, with a gap at its steps.
const RAILS: [[[f32; 2]; 2]; 4] = [
    [[DECK[2] - 0.08, DECK[1] + 0.05], [DECK[2] - 0.08, DOWN - 0.65]],
    [[DECK[2] - 0.08, DOWN + 0.65], [DECK[2] - 0.08, DECK[3] - 0.08]],
    [[DECK[2] - 0.08, DECK[3] - 0.08], [DECK[0] + 0.08, DECK[3] - 0.08]],
    [[DECK[0] + 0.08, DECK[3] - 0.08], [DECK[0] + 0.08, DECK[1] + 0.05]],
];

fn posts() -> impl Iterator<Item = [f32; 2]> {
    POSTS
        .into_iter()
        .map(|u| [u, EDGE])
        .chain(SIDE[1..].iter().map(|&v| [POSTS[3], v]))
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    LOT.draw(s);
    walls(s);
    chimneys(s);
    porch(s);
    roofs(s);
    deck(s);
    for (at, tall) in PALMS {
        fan_palm(s, at, tall);
    }
    lantern(s, LAMP);
}

/// A window in a white frame with a black sash, two panes wide and two high.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.13, u + half + 0.13],
        [foot, top + 0.16],
        [0.0, 0.05],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.17, u + half + 0.17],
        [foot - 0.08, foot],
        [0.0, 0.1],
    );
    slab(s, SASH, f, [u - half, u + half], [foot + 0.02, top], [0.05, 0.056]);
    let middle = (foot + top) / 2.0;
    for y in [[foot + 0.08, middle - 0.03], [middle + 0.03, top - 0.05]] {
        for side in [-1.0f32, 1.0] {
            let (a, b) = (u + side * 0.018, u + side * (half - 0.05));
            panel(s, M(Mat::Glass), f, [a.min(b), a.max(b)], y, 0.06);
        }
    }
}

fn walls(s: &mut Scene) {
    let top = EAVES - 0.28;
    let y = [FOOT, FLOOR, top];
    let (up_, down) = ([37.95, 40.1], [FLOOR + 0.6, FLOOR + 2.75]);
    let front = SITE.facing(MAIN[1]);
    siding(s, BOARDS, front, [MAIN[0], MAIN[2]], y);
    for u in [-0.1, 2.7, 5.4] {
        window(s, front, u, 0.42, up_);
    }
    for u in [2.7, 5.2] {
        window(s, front, u, 0.42, down);
    }
    door(s, front, 0.0);
    let west = SITE.right(MAIN[2]);
    siding(s, BOARDS, west, [MAIN[1], BAY[1]], y);
    for v in [5.4, 8.55] {
        window(s, west, v, 0.4, up_);
    }
    window(s, west, 5.4, 0.4, down);
    // The side door stands in the short wall that looks to High Street.
    let short = SITE.facing(BAY[1]);
    siding(s, BOARDS, short, [BAY[0], BAY[2]], y);
    door(s, short, 7.2);
    let bay = SITE.right(BAY[2]);
    siding(s, BOARDS, bay, [BAY[1], BAY[3]], y);
    for v in [10.35, 13.5] {
        window(s, bay, v, 0.42, up_);
        window(s, bay, v, 0.42, down);
    }
    siding(s, BOARDS, SITE.behind(BAY[3]), [-BAY[2], -REAR[2]], y);
    let rear = SITE.right(REAR[2]);
    siding(s, BOARDS, rear, [REAR[1], REAR[3]], y);
    for v in [15.8, 18.6, 21.6] {
        window(s, rear, v, 0.4, up_);
    }
    for v in [15.5, 16.8] {
        window(s, rear, v, 0.33, [FLOOR + 1.3, FLOOR + 2.6]);
    }
    window(s, rear, 21.0, 0.4, down);
    let east = SITE.left(MAIN[0]);
    siding(s, BOARDS, east, [-MAIN[3], -MAIN[1]], y);
    for v in [6.5, 11.0, 15.5, 20.0] {
        window(s, east, -v, 0.42, up_);
        window(s, east, -v, 0.42, down);
    }
    let back = SITE.behind(MAIN[3]);
    siding(s, BOARDS, back, [-REAR[2], -MAIN[0]], y);
    for u in [0.8, 5.6] {
        window(s, back, -u, 0.42, up_);
    }
    window(s, back, -0.8, 0.42, down);
    slab(s, TRIM, back, [-4.6, -3.4], [FLOOR - 0.05, FLOOR + 2.3], [0.0, 0.05]);
    leaf(s, back, [-4.0, 0.46], [FLOOR - 0.05, FLOOR + 2.1], [SASH, C(0x15171a)]);
    // The board under the eaves, with a small bracket at each corner of the front.
    for (f, across) in [
        (front, [MAIN[0], MAIN[2]]),
        (west, [MAIN[1], BAY[1]]),
        (bay, [BAY[1], BAY[3]]),
        (rear, [REAR[1], REAR[3]]),
        (east, [-MAIN[3], -MAIN[1]]),
        (back, [-REAR[2], -MAIN[0]]),
    ] {
        slab(s, TRIM, f, across, [top, EAVES - 0.03], [0.0, 0.09]);
    }
    for (f, u) in [(front, MAIN[0] + 0.06), (front, MAIN[2] - 0.06), (west, MAIN[1] + 0.06)] {
        slab(
            s,
            TRIM,
            f,
            [u - 0.05, u + 0.05],
            [top - 0.1, EAVES - 0.04],
            [0.09, 0.36],
        );
    }
    // Lanterns on the wall under the porch.
    for (f, u) in [(front, 1.35), (front, 3.95), (west, 4.6)] {
        slab(
            s,
            SASH,
            f,
            [u - 0.09, u + 0.09],
            [FLOOR + 1.85, FLOOR + 2.2],
            [0.05, 0.22],
        );
    }
}

/// A dark door with a glazed light over it.
fn door(s: &mut Scene, f: Face, u: f32) {
    slab(s, TRIM, f, [u - 0.62, u + 0.62], [FLOOR, FLOOR + 2.8], [0.0, 0.05]);
    leaf(s, f, [u, 0.46], [FLOOR, FLOOR + 2.1], [SASH, C(0x15171a)]);
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - 0.46, u + 0.46],
        [FLOOR + 2.22, FLOOR + 2.68],
        0.056,
    );
}

fn chimneys(s: &mut Scene) {
    // Where their brick shows in the wall; the second has a wider foot.
    let (west, bay) = (SITE.right(MAIN[2]), SITE.right(BAY[2]));
    slab(
        s,
        BRICK,
        west,
        [FIRST[0] - 0.62, FIRST[0] + 0.62],
        [FLOOR, EAVES - 0.28],
        [0.0, 0.055],
    );
    slab(
        s,
        BRICK,
        bay,
        [SECOND[0] - 0.55, SECOND[0] + 0.55],
        [FOOT, EAVES - 0.28],
        [0.0, 0.055],
    );
    slab(
        s,
        BRICK,
        bay,
        [SECOND[0] - 0.8, SECOND[0] + 0.8],
        [FOOT, FLOOR + 0.2],
        [0.055, 0.075],
    );
    slab(
        s,
        BRICK,
        bay,
        [SECOND[0] - 0.42, SECOND[0] + 0.42],
        [EAVES, 42.75],
        [0.0, 0.055],
    );
    let [v, u] = FIRST;
    for (deep, wide, y) in [
        (0.34, 0.62, [40.9, 41.9]),
        (0.31, 0.55, [41.9, 42.35]),
        (0.28, 0.48, [42.35, 42.8]),
        (0.26, 0.42, [42.8, 43.5]),
        (0.29, 0.47, [43.5, 43.7]),
        (0.32, 0.52, [43.7, 43.95]),
        (0.36, 0.57, [43.95, 44.35]),
    ] {
        SITE.cuboid(s, BRICK, [u - deep, u + deep], y, [v - wide, v + wide]);
    }
    let [v2, u2] = SECOND;
    for (more, y) in [(0.0, [42.0, 44.0]), (0.05, [44.0, 44.12]), (0.09, [44.12, 44.35])] {
        SITE.cuboid(
            s,
            BRICK,
            [u2 - 0.3 - more, u2 + 0.3 + more],
            y,
            [v2 - 0.42 - more, v2 + 0.42 + more],
        );
    }
    for [v, u] in [FIRST, SECOND] {
        for way in [-0.24, 0.24] {
            let p = SITE.at(u, v + way);
            lathe(
                s,
                POT,
                [p.x, p.y],
                &[
                    (44.35, 0.15),
                    (44.55, 0.12),
                    (44.75, 0.13),
                    (44.8, 0.18),
                    (44.92, 0.18),
                    (44.97, 0.1),
                ],
                8,
                0.0,
            );
        }
    }
}

fn porch(s: &mut Scene) {
    let beam = 36.4;
    for at in posts() {
        pillar(s, &PAINT, &SITE, at, [FLOOR, beam], 0.15);
    }
    // The deep white beam round the corner, its moulding, and the flat roof.
    let line = [
        [POSTS[0], PORCH[3]],
        [POSTS[0], EDGE],
        [POSTS[3], EDGE],
        [POSTS[3], BAY[1]],
    ];
    SITE.run(s, TRIM, &line, [-0.15, 0.15], [beam, 36.82]);
    SITE.run(s, SHADE, &line, [0.15, 0.17], [beam + 0.12, beam + 0.15]);
    let [u0, v0, u1, _] = [PORCH[0] - 0.12, PORCH[1] - 0.12, PORCH[2] + 0.12, 0.0];
    SITE.run(
        s,
        TRIM,
        &[[u0, PORCH[3]], [u0, v0], [u1, v0], [u1, BAY[1]]],
        [-0.25, 0.0],
        [36.82, 36.93],
    );
    let paint = [C(0xd9d7cf), TRIM];
    let (low, high, wall) = (36.95, 37.12, MAIN[1]);
    SITE.slope(
        s,
        paint,
        &[
            [u0, low, v0],
            [u1, low, v0],
            [MAIN[2], high, wall],
            [MAIN[0], high, wall],
        ],
    );
    SITE.slope(
        s,
        paint,
        &[
            [u1, low, v0],
            [u1, low, BAY[1]],
            [MAIN[2], high, BAY[1]],
            [MAIN[2], high, wall],
        ],
    );
    SITE.slope(s, paint, &[[u0, low, v0], [MAIN[0], high, wall], [u0, low, wall]]);
    // The ceiling.
    SITE.level(
        s,
        C(0xe3e4dd),
        &[[POSTS[0], EDGE], [POSTS[3], EDGE], [POSTS[3], wall], [POSTS[0], wall]],
        36.7,
        false,
    );
    SITE.level(
        s,
        C(0xe3e4dd),
        &[[MAIN[2], wall], [POSTS[3], wall], [POSTS[3], BAY[1]], [MAIN[2], BAY[1]]],
        36.7,
        false,
    );
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM];
    let (low, ridge) = (EAVES + 0.02, 44.15);
    let [u0, v0, u1, v1] = [MAIN[0] - 0.42, MAIN[1] - 0.45, MAIN[2] + 0.45, MAIN[3] + 0.45];
    SITE.hip(s, ROOF, [u0, v0, u1, v1], [2.62, 7.4, 2.7, 20.0], [low, ridge]);
    SITE.level(s, TRIM, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], EAVES - 0.02, false);
    SITE.run(
        s,
        TRIM,
        &[[u0, v1], [u0, v0], [u1, v0], [u1, BAY[1]]],
        [-0.04, 0.05],
        [EAVES - 0.12, EAVES + 0.01],
    );
    // The gable to Orange Street, with a moulding along its edges and one across its foot.
    let (a, b, tip) = (BAY[1] - 0.35, BAY[3] + 0.35, 43.3);
    SITE.gable(
        s,
        [ROOF, TRIM, BOARDS[0]],
        [2.7, a, BAY[2] + 0.45, b],
        false,
        [low, tip],
        0.45,
    );
    let (f, middle) = (SITE.right(BAY[2]), (a + b) / 2.0);
    slab(s, TRIM, f, [a, b], [EAVES - 0.1, EAVES + 0.05], [0.0, 0.4]);
    for (end, way) in [(a, 1.0), (b, -1.0)] {
        bar(
            s,
            TRIM,
            f,
            [end + way * 0.05, low - 0.02],
            [middle, tip - 0.1],
            0.2,
            [0.38, 0.44],
        );
        bar(
            s,
            TRIM,
            f,
            [end + way * 0.75, low + 0.16],
            [middle, tip - 0.5],
            0.12,
            [0.0, 0.05],
        );
    }
    // The part behind it, where the slope runs out nearly level.
    SITE.slope(
        s,
        paint,
        &[
            [MAIN[2] + 0.1, 41.33, BAY[3]],
            [REAR[2] + 0.42, low, BAY[3]],
            [REAR[2] + 0.42, low, v1],
            [MAIN[2] + 0.1, 41.33, v1],
        ],
    );
    SITE.run(
        s,
        TRIM,
        &[[REAR[2] + 0.42, BAY[3] + 0.35], [REAR[2] + 0.42, v1], [u0, v1]],
        [-0.04, 0.05],
        [EAVES - 0.12, EAVES + 0.01],
    );
    // The dormer over the front, with two windows of diamond panes.
    let (left, right, face) = (1.25, 4.05, 5.15);
    SITE.cuboid(s, TRIM, [left, right], [41.9, 42.95], [face, 7.5]);
    let f = SITE.facing(face);
    for u in [2.05, 3.25] {
        slab(s, SHADE, f, [u - 0.5, u + 0.5], [42.3, 42.84], [0.0, 0.03]);
        panel(s, M(Mat::Glass), f, [u - 0.44, u + 0.44], [42.35, 42.79], 0.036);
        for i in 0..4 {
            let at = u - 0.44 + 0.22 * i as f32;
            bar(s, TRIM, f, [at, 42.36], [at + 0.22, 42.78], 0.02, [0.036, 0.042]);
            bar(s, TRIM, f, [at + 0.22, 42.36], [at, 42.78], 0.02, [0.036, 0.042]);
        }
    }
    let eaves = [left - 0.5, face - 0.5, right + 0.5, 8.6];
    SITE.hip(s, ROOF, eaves, [2.62, 6.6, 2.7, 7.6], [42.98, 44.08]);
    SITE.run(
        s,
        TRIM,
        &[
            [eaves[0], 7.0],
            [eaves[0], eaves[1]],
            [eaves[2], eaves[1]],
            [eaves[2], 7.0],
        ],
        [-0.3, 0.03],
        [42.88, 42.97],
    );
}

fn deck(s: &mut Scene) {
    for [a, b] in RAILS {
        balusters(s, TRIM, &SITE, &[a, b], FLOOR - 0.05);
    }
    for u in [DECK[0] + 0.12, 2.6, DECK[2] - 0.12] {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.07, u + 0.07],
            [FOOT, FLOOR - 0.25],
            [DECK[3] - 0.2, DECK[3] - 0.06],
        );
    }
}

/// A windmill palm: a thin trunk in brown fibre, old leaves that hang under the crown, and leaves like fans.
pub fn fan_palm(s: &mut Scene, at: Vec2, tall: f32) {
    let base = up(at, 0.0);
    let spread = (tall * 0.3).clamp(0.7, 1.35);
    let neck = base.y + tall - spread * 0.75;
    let place = [at.x, at.y];
    drum(s, C(0x6a5440), place, (base.y - 0.2, 0.13), (neck, 0.11), 7, 0.0);
    drum(
        s,
        C(0x84694a),
        place,
        (neck - spread * 1.1, 0.13),
        (neck - 0.1, spread * 0.34),
        9,
        0.3,
    );
    for i in 0..22 {
        let way = Vec2::from_angle(2.4 * i as f32);
        let out = Vec3::new(way.x, 0.0, way.y);
        let rise = 1.15 - 0.075 * i as f32;
        let stalk = Vec3::new(0.0, neck, 0.0) + Vec3::new(at.x, 0.0, at.y);
        let hub = stalk + (out * 0.62 + Vec3::Y * rise * 0.62) * spread;
        let side = Vec3::Y.cross(out);
        let along = (out + Vec3::Y * (rise - 0.35)).normalize();
        for (n, facing) in [(1.0, Vec3::Y), (-1.0, -Vec3::Y)] {
            let normal = (facing - along * facing.dot(along)).normalize();
            tri(
                s,
                M(Mat::FreshLeaf),
                [stalk - side * 0.02, stalk + side * 0.02, hub],
                normal,
            );
            for j in 0..7 {
                let blade = |t: f32, far: f32| hub + (along * t.cos() + side * t.sin()) * spread * far;
                let turn = -1.35 + 0.45 * j as f32;
                tri(
                    s,
                    M(if (i + j) % 3 == 0 {
                        Mat::DarkLeaf
                    } else {
                        Mat::FreshLeaf
                    }),
                    [hub, blade(turn - 0.13 * n, 0.5), blade(turn, 0.72)],
                    normal,
                );
                tri(
                    s,
                    M(Mat::FreshLeaf),
                    [hub, blade(turn, 0.72), blade(turn + 0.13 * n, 0.5)],
                    normal,
                );
            }
        }
    }
}

#[test]
fn a_visitor_can_walk_round_the_porch_to_both_doors() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [0.9, -8.0],
        [-4.0, -7.0, 13.2, 22.0],
        &[
            ("the front door", [0.0, 3.5], FLOOR),
            ("the side door", [7.2, 8.4], FLOOR),
            (
                "the walk to Orange Street",
                [11.5, STEPS],
                map::ground(SITE.at(11.5, STEPS)),
            ),
        ],
    );
}
