//! 963 High Street: a wooden house of about 1880 with a gabled bay in front, flat white decks on its steep roofs and a deep
//! porch on brick piers, behind two large conifers. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-963.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::climb,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, entrance, flight, siding, window},
            kit::Model,
            outdoors::{handrail, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0514"],
    address: "963 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs and decks, porch and garage, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "Brick piers and white rail of the porch, ground cover on the bank, steps in it with iron rails, walk",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "White decks, chimneys, gravel yard, concrete strip and the garage's roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Where along the front the steps and the door are, all windows and doors, and the walls of the garage",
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
    at: Vec2::new(-638.0, 484.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        let mut all = vec![
            (SITE.plan(MAIN), 46.0),
            (SITE.plan(BAY), 45.65),
            (SITE.plan(EAST), 45.45),
            (SITE.plan(PORCH_ROOF), 39.2),
        ];
        all.extend([
            (SITE.plan(WING), 44.05),
            (SITE.plan(FLAT_WING), 42.4),
            (SITE.plan(GARAGE), 38.1),
        ]);
        all
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        for (i, (mat, outline)) in GROUND.iter().enumerate() {
            s.lay(tile, *mat, &SITE.outline(outline), 1 + i as i32);
        }
        for bed in BANK {
            s.lay(tile, Mat::Ivy, &SITE.plan(bed), 1);
        }
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-640.68, 493.82, -23.4));

const TRIM: Ink = C(0xf0efea);
const SHADE: Ink = C(0xc6c5bf);
const ROOF: Ink = C(0x5f605d);
const DECK: Ink = C(0xecebe5);
const BRICK: Ink = M(Mat::RedBrick);
const PIER: Ink = C(0x5f3a2e);
const BOARDS: [Ink; 4] = [C(0xe8e7e2), C(0xc8c7c1), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const PLAIN: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: true,
};
const SMALL: Sash = Sash {
    panes: [1, 1],
    shutters: false,
    cornice: false,
};
const DARK: [Ink; 2] = [C(0x3b2a20), C(0x281b14)];

/// The house, its gabled bay at the left of the front, and the part under its own roof at the right.
const MAIN: [f32; 4] = [0.45, 3.4, 13.75, 14.3];
const BAY: [f32; 4] = [0.45, 1.1, 6.1, 3.41];
const EAST: [f32; 4] = [9.0, 2.5, 13.75, 3.41];
/// The wing behind under a ridge, and the one beside it under a flat roof.
const WING: [f32; 4] = [1.2, 14.29, 6.2, 20.5];
const FLAT_WING: [f32; 4] = [6.19, 14.29, 11.4, 20.4];
const PORCH: [f32; 4] = [0.3, -2.6, 14.6, 3.41];
const PORCH_ROOF: [f32; 4] = [0.0, -2.95, 14.9, 3.4];
const GARAGE: [f32; 4] = [10.6, 37.1, 15.5, 44.8];
const FOOT: f32 = 33.3;
const FLOOR: f32 = 34.75;
const EAVES: f32 = 42.45;
const BEAM: f32 = 37.85;
/// The piers of the porch: along its front, and the steps between two of them.
const PIERS: [f32; 6] = [0.6, 3.5, 6.4, 9.4, 11.85, 14.3];
const LINE: f32 = -2.3;
const DOOR: f32 = 7.55;
const MIDDLE: f32 = 7.9;
const STEPS: [f32; 2] = [-4.1, -2.6];
/// The steps in the bank.
const STAIR: f32 = 10.9;
const CLIMB: [[f32; 2]; 2] = [[-14.6, 31.85], [-12.2, 33.05]];
const BANK: [[f32; 4]; 2] = [[-1.5, -14.4, 9.7, -11.0], [12.1, -14.4, 15.4, -11.0]];
const GROUND: &[(Mat, &[[f32; 2]])] = &[
    (
        Mat::Dirt,
        &[
            [-0.5, 22.6],
            [5.6, 22.6],
            [12.9, 22.6],
            [12.4, 31.0],
            [9.5, 33.4],
            [2.0, 33.8],
            [0.6, 29.0],
        ],
    ),
    (
        Mat::Concrete,
        &[
            [12.9, 21.5],
            [14.3, 21.0],
            [13.7, 28.0],
            [13.4, 35.7],
            [14.9, 36.2],
            [14.9, 37.1],
            [11.0, 37.1],
            [11.2, 36.0],
            [12.5, 35.5],
            [12.8, 28.0],
        ],
    ),
    (
        Mat::Concrete,
        &[
            [10.1, -12.2],
            [11.7, -12.2],
            [11.5, -10.2],
            [8.9, -4.1],
            [7.0, -4.1],
            [8.6, -7.5],
        ],
    ),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [MAIN, BAY, EAST, WING] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    m.solid(Mat::Trim, SITE.plan(FLAT_WING), FOOT, 41.6);
    // The porch goes round the bay and the part at the right.
    let [u0, v0, u1, _] = PORCH;
    for part in [
        [u0, v0, u1, BAY[1]],
        [BAY[2], BAY[1], u1, EAST[1]],
        [BAY[2], EAST[1], EAST[0], MAIN[1]],
        [MAIN[2], EAST[1], u1, MAIN[1]],
    ] {
        m.floor(SITE.plan(part), FLOOR, 0.16, Mat::PaintGrey, Mat::Pine);
    }
    m.solid(
        Mat::RedBrick,
        SITE.plan([u0 + 0.06, v0 + 0.06, u1 - 0.06, BAY[1]]),
        FOOT,
        FLOOR - 0.15,
    );
    m.solid(
        Mat::RedBrick,
        SITE.plan([BAY[2], BAY[1], u1 - 0.06, MAIN[1]]),
        FOOT,
        FLOOR - 0.15,
    );
    let (foot, head) = (SITE.at(MIDDLE, STEPS[0]), SITE.at(MIDDLE, STEPS[1]));
    flight(&mut m, foot, head, 2.2, [map::ground(foot), FLOOR], Mat::Slate);
    climb(&mut m, &SITE, STAIR, 1.7, CLIMB, Mat::Concrete);
    for u in [STAIR - 0.78, STAIR + 0.78] {
        handrail(
            &mut m,
            SITE.at(u, CLIMB[0][0]),
            SITE.at(u, CLIMB[1][0]),
            [CLIMB[0][1], CLIMB[1][1]],
            Mat::Metal,
        );
    }
    m.solid(Mat::RedBrick, SITE.plan(GARAGE), 33.6, 36.95);
    // The posts of the small roof at the back door.
    for u in [6.0, 8.8, 11.6] {
        m.solid(Mat::Trim, SITE.plan([u - 0.06, 21.84, u + 0.06, 21.96]), 33.7, 37.1);
    }
    m
});

/// `[u, v, size]` of each shrub before the porch.
const SHRUBS: [[f32; 3]; 6] = [
    [1.5, -3.2, 0.4],
    [3.0, -3.2, 0.42],
    [4.6, -3.2, 0.4],
    [10.7, -3.2, 0.42],
    [12.2, -3.2, 0.4],
    [13.6, -3.2, 0.42],
];

/// The white rails of the porch: all but where the steps are.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let mut all: Vec<_> = PIERS
        .windows(2)
        .filter(|w| !(w[0] < MIDDLE && MIDDLE < w[1]))
        .map(|w| [[w[0] + 0.24, LINE], [w[1] - 0.24, LINE]])
        .collect();
    all.push([[PIERS[0], BAY[1]], [PIERS[0], LINE + 0.24]]);
    all.push([[PIERS[5], LINE + 0.24], [PIERS[5], MAIN[1]]]);
    all
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    walls(s);
    porch(s);
    roofs(s);
    behind(s);
    for [u, v, size] in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
}

fn walls(s: &mut Scene) {
    let (upper, lower) = ([39.9, 41.7], [FLOOR + 0.55, FLOOR + 2.6]);
    let y = [FLOOR - 0.1, FLOOR, EAVES - 0.2];
    // The front: the bay, its side, the wall with the door, and the part at the right.
    let bay = SITE.facing(BAY[1]);
    siding(s, BOARDS, bay, [BAY[0], BAY[2]], y);
    for u in [2.2, 4.35] {
        window(s, &PAINT, bay, [u, 0.45], upper, PLAIN);
        window(s, &PAINT, bay, [u, 0.45], lower, PLAIN);
    }
    siding(s, BOARDS, SITE.right(BAY[2]), [BAY[1], MAIN[1]], y);
    let f = SITE.facing(MAIN[1]);
    siding(s, BOARDS, f, [BAY[2], EAST[0]], y);
    entrance(s, &PAINT, f, DOOR, [FLOOR, FLOOR + 2.75], DARK);
    window(s, &PAINT, f, [DOOR, 0.45], upper, PLAIN);
    siding(s, BOARDS, SITE.left(EAST[0]), [-MAIN[1], -EAST[1]], y);
    let east = SITE.facing(EAST[1]);
    siding(s, BOARDS, east, [EAST[0], EAST[2]], y);
    for u in [10.3, 12.45] {
        window(s, &PAINT, east, [u, 0.45], upper, PLAIN);
        window(s, &PAINT, east, [u, 0.45], lower, PLAIN);
    }
    // The sides.
    let y = [FOOT, FLOOR - 0.15, EAVES - 0.2];
    let left = SITE.left(MAIN[0]);
    siding(s, BOARDS, left, [-MAIN[3], -BAY[1]], y);
    for v in [2.6, 6.2, 9.0, 12.6] {
        window(s, &PAINT, left, [-v, 0.42], upper, PLAIN);
        window(s, &PAINT, left, [-v, 0.42], lower, PLAIN);
    }
    let right = SITE.right(MAIN[2]);
    siding(s, BOARDS, right, [EAST[1], MAIN[3]], y);
    for v in [5.6, 8.6, 12.0] {
        window(s, &PAINT, right, [v, 0.42], upper, PLAIN);
        window(s, &PAINT, right, [v, 0.42], lower, PLAIN);
    }
    // The back.
    let back = SITE.behind(MAIN[3]);
    siding(s, BOARDS, back, [-MAIN[2], -FLAT_WING[2]], y);
    siding(s, BOARDS, back, [-WING[0], -MAIN[0]], y);
    let left = SITE.left(WING[0]);
    siding(s, BOARDS, left, [-WING[3], -WING[1]], y);
    for v in [16.0, 18.8] {
        window(s, &PAINT, left, [-v, 0.42], upper, SMALL);
        window(s, &PAINT, left, [-v, 0.42], lower, SMALL);
    }
    let back = SITE.behind(WING[3]);
    siding(s, BOARDS, back, [-WING[2], -WING[0]], y);
    window(s, &PAINT, back, [-3.6, 0.42], upper, SMALL);
    window(s, &PAINT, back, [-3.0, 0.42], lower, SMALL);
    let y = [FOOT, FLOOR - 0.15, 41.5];
    let upper = [39.6, 41.1];
    let right = SITE.right(FLAT_WING[2]);
    siding(s, BOARDS, right, [FLAT_WING[1], FLAT_WING[3]], y);
    for v in [15.9, 18.6] {
        window(s, &PAINT, right, [v, 0.42], upper, SMALL);
        window(s, &PAINT, right, [v, 0.42], lower, SMALL);
    }
    let back = SITE.behind(FLAT_WING[3]);
    siding(s, BOARDS, back, [-FLAT_WING[2], -FLAT_WING[0]], y);
    for u in [7.6, 10.1] {
        window(s, &PAINT, back, [-u, 0.42], upper, SMALL);
    }
    window(s, &PAINT, back, [-10.1, 0.42], lower, SMALL);
    let ground = map::ground(SITE.at(8.0, FLAT_WING[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-8.55, -7.45],
        [ground - 0.1, ground + 2.2],
        [0.0, 0.055],
    );
    panel(
        s,
        M(Mat::Glass),
        back,
        [-8.36, -7.64],
        [ground + 1.0, ground + 1.95],
        0.06,
    );
    slab(
        s,
        SHADE,
        back,
        [-8.36, -7.64],
        [ground + 0.2, ground + 0.85],
        [0.055, 0.065],
    );
}

fn porch(s: &mut Scene) {
    for u in PIERS {
        SITE.cuboid(
            s,
            PIER,
            [u - 0.24, u + 0.24],
            [FLOOR, BEAM - 0.12],
            [LINE - 0.24, LINE + 0.24],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.29, u + 0.29],
            [BEAM - 0.12, BEAM],
            [LINE - 0.29, LINE + 0.29],
        );
        // Two pale bands of stone.
        for y in [FLOOR + 0.86, FLOOR + 2.0] {
            SITE.cuboid(
                s,
                SHADE,
                [u - 0.26, u + 0.26],
                [y, y + 0.08],
                [LINE - 0.26, LINE + 0.26],
            );
        }
    }
    for line in rails() {
        balusters(s, TRIM, &SITE, &line, FLOOR);
    }
    let line = [
        [PIERS[0], BAY[1]],
        [PIERS[0], LINE],
        [PIERS[5], LINE],
        [PIERS[5], EAST[1] + 0.9],
    ];
    SITE.run(s, TRIM, &line, [-0.18, 0.18], [BEAM, 38.24]);
    SITE.run(s, TRIM, &line, [0.0, 0.6], [38.24, 38.43]);
    let [u0, v0, u1, v1] = PORCH_ROOF;
    SITE.level(
        s,
        TRIM,
        &[[PIERS[0], LINE], [PIERS[5], LINE], [PIERS[5], v1], [PIERS[0], v1]],
        38.2,
        false,
    );
    // The roof, up to the bay and beside it.
    let paint = [ROOF, TRIM];
    let high = |v: f32| 38.44 + (v - v0) * 0.12;
    for [a, b, back] in [[u0, BAY[2], BAY[1]], [BAY[2], EAST[0], MAIN[1]], [EAST[0], u1, EAST[1]]] {
        SITE.slope(
            s,
            paint,
            &[
                [a, high(v0), v0],
                [b, high(v0), v0],
                [b, high(back), back],
                [a, high(back), back],
            ],
        );
    }
    SITE.slope(
        s,
        paint,
        &[
            [MAIN[2], high(EAST[1]), EAST[1]],
            [u1, high(EAST[1]), EAST[1]],
            [u1, high(v1), v1],
            [MAIN[2], high(v1), v1],
        ],
    );
}

fn roofs(s: &mut Scene) {
    let low = EAVES + 0.02;
    let deck = [3.4, 5.6, 11.4, 12.0];
    let [u0, v0, u1, v1] = [0.0, 2.9, 14.2, 14.75];
    SITE.hip(s, ROOF, [u0, v0, u1, v1], deck, [low, 45.93]);
    SITE.level(
        s,
        DECK,
        &[
            [deck[0], deck[1]],
            [deck[2], deck[1]],
            [deck[2], deck[3]],
            [deck[0], deck[3]],
        ],
        45.96,
        true,
    );
    SITE.run(
        s,
        TRIM,
        &[
            [7.0, deck[1]],
            [deck[2], deck[1]],
            [deck[2], deck[3]],
            [deck[0], deck[3]],
            [deck[0], deck[1]],
            [7.0, deck[1]],
        ],
        [-0.06, 0.05],
        [45.86, 46.0],
    );
    SITE.level(s, TRIM, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], EAVES - 0.02, false);
    // The part at the right has a hip of its own, and the bay a gable with a carved board.
    SITE.hip(
        s,
        ROOF,
        [8.6, 2.05, u1, 7.0],
        [11.35, 4.7, 11.45, 7.0],
        [low + 0.01, 45.4],
    );
    SITE.level(
        s,
        TRIM,
        &[[8.6, 2.05], [u1, 2.05], [u1, 3.4], [8.6, 3.4]],
        EAVES - 0.024,
        false,
    );
    SITE.gable(
        s,
        [ROOF, TRIM, BOARDS[0]],
        [0.0, 0.6, 6.55, 6.8],
        true,
        [low + 0.005, 45.65],
        0.5,
    );
    SITE.level(
        s,
        TRIM,
        &[[0.0, 0.6], [6.55, 0.6], [6.55, 3.2], [0.0, 3.2]],
        EAVES - 0.028,
        false,
    );
    let f = SITE.facing(1.1);
    let middle = 3.275;
    slab(s, TRIM, f, [0.5, 6.05], [EAVES - 0.1, EAVES + 0.12], [0.0, 0.1]);
    for way in [-1.0, 1.0] {
        bar(
            s,
            TRIM,
            f,
            [middle + way * 3.15, low + 0.1],
            [middle, 45.5],
            0.26,
            [0.42, 0.49],
        );
        window(s, &PAINT, f, [middle + way * 0.42, 0.24], [42.95, 43.9], SMALL);
    }
    // The curve between the boards near the tip.
    let curve = |r: f32| -> Vec<[f32; 2]> { circle(middle, 43.75, r, 0.35, std::f32::consts::PI - 0.35, 12) };
    band(s, TRIM, f, &curve(0.92), &curve(1.06), [0.43, 0.48]);
    // The mouldings along the eaves.
    SITE.run(
        s,
        TRIM,
        &[[u1, 2.05], [u1, v1], [11.7, v1]],
        [-0.12, 0.03],
        [EAVES - 0.16, low],
    );
    SITE.run(s, TRIM, &[[8.6, 2.05], [u1, 2.05]], [-0.12, 0.03], [EAVES - 0.16, low]);
    SITE.run(s, TRIM, &[[u0, v1], [u0, 0.6]], [-0.12, 0.03], [EAVES - 0.16, low]);
    SITE.run(s, TRIM, &[[6.55, v0], [8.6, v0]], [-0.12, 0.03], [EAVES - 0.16, low]);
    for ([u, v], [w, d], foot, top) in [
        ([11.2, 8.2], [0.36, 0.42], 45.5, 48.1),
        ([1.35, 3.6], [0.3, 0.55], 43.3, 46.7),
        ([1.2, 11.2], [0.3, 0.55], 43.2, 46.0),
    ] {
        SITE.chimney(s, BRICK, [u, v], [w, d], [foot, top]);
    }
    // The wings behind: a ridge with a hip at its end, and the white flat roof.
    SITE.hip(
        s,
        ROOF,
        [0.8, 13.6, 6.35, 20.95],
        [3.55, 13.7, 3.65, 18.4],
        [low - 0.01, 44.02],
    );
    SITE.level(
        s,
        TRIM,
        &[[0.8, v1], [6.35, v1], [6.35, 20.95], [0.8, 20.95]],
        EAVES - 0.03,
        false,
    );
    SITE.slope(
        s,
        [DECK, TRIM],
        &[
            [6.1, 42.3, v1 - 0.2],
            [11.75, 42.3, v1 - 0.2],
            [11.75, 41.72, 20.75],
            [6.1, 41.72, 20.75],
        ],
    );
    SITE.cuboid(
        s,
        BOARDS[0],
        [6.2, FLAT_WING[2] - 0.01],
        [41.59, 41.75],
        [FLAT_WING[1], FLAT_WING[3] - 0.01],
    );
    poly(
        s,
        BOARDS[0],
        SITE.right(FLAT_WING[2]),
        &[
            [v1 - 0.2, 41.5],
            [FLAT_WING[3], 41.5],
            [FLAT_WING[3], 41.7],
            [v1 - 0.2, 42.24],
        ],
        0.005,
    );
}

fn behind(s: &mut Scene) {
    // The small roof at the back door.
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [5.6, 37.6, FLAT_WING[3] + 0.1],
            [11.9, 37.6, FLAT_WING[3] + 0.1],
            [11.9, 37.2, 22.3],
            [5.6, 37.2, 22.3],
        ],
    );
    SITE.cuboid(s, TRIM, [5.8, 11.8], [36.98, 37.14], [21.82, 21.98]);
    // The garage: brick under a red-brown roof, its door to the concrete strip.
    let [u0, v0, u1, v1] = GARAGE;
    SITE.gable(
        s,
        [C(0x6b3f38), TRIM, BRICK],
        [u0 - 0.35, v0 - 0.35, u1 + 0.35, v1 + 0.35],
        true,
        [36.92, 38.08],
        0.35,
    );
    let f = SITE.facing(v0);
    let ground = map::ground(SITE.at(13.0, v0 - 0.4));
    slab(s, TRIM, f, [11.45, 14.65], [ground - 0.1, ground + 2.35], [0.0, 0.055]);
    for i in 0..4 {
        slab(
            s,
            SHADE,
            f,
            [11.58, 14.52],
            [ground + 0.04 + 0.55 * i as f32, ground + 0.55 + 0.55 * i as f32],
            [0.055, 0.075],
        );
    }
    window(s, &PAINT, SITE.left(u0), [-41.0, 0.5], [34.9, 36.0], SMALL);
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -15.4],
        [-0.9, -15.0, 16.0, 23.6],
        &[
            ("the door", [DOOR, 2.7], FLOOR),
            ("the western end of the porch", [1.8, -0.8], FLOOR),
            ("the eastern end of the porch", [13.2, 0.6], FLOOR),
            ("the back door", [8.0, 21.1], map::ground(SITE.at(8.0, 21.1))),
        ],
    );
}
