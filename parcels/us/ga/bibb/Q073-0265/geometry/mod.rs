//! 1061 High Street: a house of 1885 that was made into four flats, with a canted bay and two front doors behind a porch
//! that bends round its western corner, and tall brick chimneys. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-1061.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, doric, flight, iron_rail, leaf, siding, window},
            kit::Model,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0265"],
    address: "1061 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs, porches and western chimneys, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "Boards, bay, both front doors, columns, railing, steps, chimneys, eastern porch, blocks at the pavement",
            known: Known::Seen,
            from: "Google Street View, June 2023, from the street and from before 1037. Trees hide parts of the front",
        },
        Evidence {
            what: "The shed behind and the lids in the pavement",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The western side, the back, most windows of the eastern side, the steps of the eastern porch, and how the porch goes on at the west",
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
    at: Vec2::new(-726.0, 527.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([MAIN[0], BAY[0][1], WING[2], MAIN[3]]), 47.3),
            (SITE.plan([1.0, -3.0, 11.6, MAIN[1]]), 40.1),
            (SITE.plan(EAST), 40.1),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-731.4, 537.6, -17.0));

const TRIM: Ink = C(0xeeece5);
const SHADE: Ink = C(0xc3bfb4);
const TAUPE: Ink = C(0xa89f95);
const ROOF: Ink = C(0x4c5054);
const BRICK: Ink = C(0xa0492f);
const BOARDS: [Ink; 4] = [TAUPE, C(0x8e867d), TRIM, SHADE];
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
const WHITE_DOOR: [Ink; 2] = [C(0xe9e7e0), C(0xcfccc3)];

/// The main house: its front corner at the east is cut off.
const MAIN: [f32; 4] = [1.5, 2.4, 10.6, 18.2];
const CUT: [[f32; 2]; 2] = [[9.5, 2.4], [10.6, 3.7]];
/// The bay beside the front doors, from left to right.
const BAY: [[f32; 2]; 4] = [[2.5, 2.4], [3.6, 0.8], [5.9, 0.8], [6.8, 2.4]];
const WING: [f32; 4] = [10.6, 7.4, 13.0, 14.4];
const BEHIND: [f32; 4] = [10.6, 14.4, 12.2, 18.2];
/// The porch in front of the wing.
const EAST: [f32; 4] = [10.6, 2.6, 13.1, 7.4];
/// The front porch, round at the west, from its western end to its eastern.
const PORCH: [[f32; 2]; 9] = [
    [1.5, 2.4],
    [1.05, 1.6],
    [1.1, 0.0],
    [1.6, -1.3],
    [2.5, -2.3],
    [3.7, -2.75],
    [5.0, -2.85],
    [11.5, -2.85],
    [11.5, 2.6],
];
/// Below the lowest ground at the house.
const FOOT: f32 = 34.0;
const FLOOR: f32 = 36.35;
const EAVES: f32 = 43.75;
const RIDGE: f32 = 47.2;
/// Where the porch's beam begins and ends.
const BEAM: [f32; 2] = [39.35, 39.85];
const COLUMNS: [[f32; 2]; 6] = [
    [1.4, 0.2],
    [2.45, -1.95],
    [4.7, -2.55],
    [6.75, -2.55],
    [9.2, -2.55],
    [11.2, -2.55],
];
/// Middle of the front steps, half their width, and where they begin and end.
const STEPS: f32 = 7.98;
const HALF: f32 = 1.05;
const RUN: [f32; 2] = [-5.2, -2.85];
const WALK: [f32; 4] = [7.35, -10.0, 8.85, -5.2];
/// The three steps between painted blocks at the pavement.
const STAIR: f32 = 8.1;
const CLIMB: [f32; 2] = [-11.1, -10.0];
/// The steps up to the eastern porch: their middle, and where they begin and end.
const SIDE_STEPS: f32 = 12.2;
const SIDE_RUN: [f32; 2] = [0.2, 2.6];
const SHED: [f32; 4] = [7.3, 20.9, 11.9, 24.7];

fn body() -> Vec<[f32; 2]> {
    SITE.outline(&[
        [MAIN[0], MAIN[1]],
        CUT[0],
        CUT[1],
        [MAIN[2], MAIN[3]],
        [MAIN[0], MAIN[3]],
    ])
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, body(), FOOT, EAVES - 0.05);
    for part in [SITE.outline(&BAY), SITE.plan(WING), SITE.plan(BEHIND)] {
        m.solid(Mat::Trim, part, FOOT, EAVES - 0.05);
    }
    m.floor(SITE.outline(&PORCH), FLOOR, 0.16, Mat::Slate, Mat::Pine);
    m.solid(Mat::Trim, SITE.outline(&inner(0.03)), FOOT, FLOOR - 0.15);
    m.floor(SITE.plan(EAST), FLOOR, 0.16, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::Trim,
        SITE.plan([EAST[0], EAST[1] + 0.1, EAST[2] - 0.1, EAST[3]]),
        FOOT,
        FLOOR - 0.15,
    );
    for (u, wide, [from, to]) in [(STEPS, HALF * 2.0, RUN), (SIDE_STEPS, 1.3, SIDE_RUN)] {
        let (foot, head) = (SITE.at(u, from), SITE.at(u, to));
        flight(&mut m, foot, head, wide, [map::ground(foot), FLOOR], Mat::Concrete);
    }
    // The sloping walls beside the front steps, with a round low wall at their foot.
    for way in [-1.0, 1.0] {
        let middle = STEPS + way * (HALF + 0.17);
        for i in 0..4 {
            let v = |i: usize| RUN[0] + 0.7 + (RUN[1] - RUN[0] - 0.7) * i as f32 / 4.0;
            m.solid(
                Mat::Trim,
                SITE.plan([middle - 0.16, v(i), middle + 0.16, v(i + 1) - 0.001]),
                FOOT,
                35.45 + 0.27 * i as f32,
            );
        }
        m.solid(
            Mat::Trim,
            SITE.plan([middle - 0.35, RUN[0] + 0.05, middle + 0.35, RUN[0] + 0.69]),
            FOOT,
            35.3,
        );
    }
    let (foot, head) = (SITE.at(STAIR, CLIMB[0]), SITE.at(STAIR, CLIMB[1]));
    flight(
        &mut m,
        foot,
        head,
        1.45,
        [map::ground(foot), map::ground(head)],
        Mat::Concrete,
    );
    for u in [STAIR - 0.98, STAIR + 0.98] {
        m.solid(
            Mat::Concrete,
            SITE.plan([u - 0.24, CLIMB[0] - 0.05, u + 0.24, CLIMB[1] + 0.25]),
            33.0,
            map::ground(head) + 0.22,
        );
    }
    m.solid(Mat::Pine, SITE.plan(SHED), 35.0, 38.35);
    m
});

/// The edge of the porch, moved in by so much, with the corners at the house left where they are.
fn inner(by: f32) -> Vec<[f32; 2]> {
    let mut line = crate::city::world::house::offset(&PORCH, -by);
    line[0] = PORCH[0];
    line[8][1] = PORCH[8][1] - 0.02;
    line
}

/// The railing from column to column, but not at the steps, and on to the wall at both ends.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let mut all: Vec<_> = COLUMNS
        .windows(2)
        .filter(|w| STEPS < w[0][0] || STEPS > w[1][0])
        .map(|w| [w[0], w[1]])
        .collect();
    all.insert(0, [[1.62, 2.3], COLUMNS[0]]);
    // The way on to the eastern porch stays open.
    all.push([COLUMNS[5], [COLUMNS[5][0], 0.9]]);
    all.push([[EAST[2] - 0.2, EAST[1] + 0.2], [EAST[2] - 0.2, EAST[3]]]);
    all
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porches(s);
    roofs(s);
    for [u, v, top] in [
        [1.75, 9.9, 47.9],
        [1.8, 4.1, 47.9],
        [10.75, 5.3, 48.5],
        [12.5, 10.9, 47.9],
        [11.9, 15.9, 47.7],
    ] {
        SITE.chimney(s, BRICK, [u, v], [0.27, 0.42], [43.4, top]);
    }
    // The shed's roof of light metal.
    let [u0, v0, u1, v1] = SHED;
    SITE.slope(
        s,
        [C(0x9fb0c0), SHADE],
        &[
            [u0 - 0.15, 38.75, v0 - 0.2],
            [u1 + 0.15, 38.75, v0 - 0.2],
            [u1 + 0.15, 38.42, v1 + 0.2],
            [u0 - 0.15, 38.42, v1 + 0.2],
        ],
    );
}

fn front(s: &mut Scene) {
    let y = [FLOOR - 0.1, FLOOR, EAVES - 0.3];
    let (upper, lower) = ([40.75, 43.05], [FLOOR + 0.35, FLOOR + 2.55]);
    let f = SITE.facing(MAIN[1]);
    siding(s, BOARDS, f, [MAIN[0], BAY[0][0]], y);
    siding(s, BOARDS, f, [BAY[3][0], CUT[0][0]], y);
    window(s, &PAINT, f, [8.2, 0.45], upper, PLAIN);
    // The two front doors, the right one in a wider frame with a carved head.
    for (u, half, frame) in [(7.45, 0.43, 0.56), (8.75, 0.47, 0.68)] {
        slab(s, TRIM, f, [u - frame, u + frame], [FLOOR, FLOOR + 2.95], [0.0, 0.055]);
        leaf(s, f, [u, half], [FLOOR, FLOOR + 2.1], WHITE_DOOR);
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - half, u + half],
            [FLOOR + 2.24, FLOOR + 2.68],
            0.061,
        );
    }
    slab(s, TRIM, f, [8.0, 9.47], [FLOOR + 2.95, FLOOR + 3.06], [0.0, 0.16]);
    slab(
        s,
        M(Mat::Glass),
        f,
        [7.41, 7.49],
        [FLOOR + 1.35, FLOOR + 1.7],
        [0.05, 0.078],
    );
    // The bay: a wide pair of windows of many panes above, narrow ones in its slanting sides, two windows below.
    for (i, w) in BAY.windows(2).enumerate() {
        let (f, half) = SITE.between(w[0], w[1]);
        siding(s, BOARDS, f, [-half, half], y);
        slab(s, TRIM, f, [-half, half], [FLOOR, FLOOR + 3.0], [0.0, 0.03]);
        if i == 1 {
            for u in [-0.36, 0.36] {
                window(
                    s,
                    &PAINT,
                    f,
                    [u, 0.33],
                    upper,
                    Sash {
                        panes: [3, 4],
                        shutters: false,
                        cornice: false,
                    },
                );
            }
            for u in [-0.56, 0.56] {
                window(s, &PAINT, f, [u, 0.38], lower, PLAIN);
            }
        } else {
            window(
                s,
                &PAINT,
                f,
                [0.0, 0.3],
                upper,
                Sash {
                    panes: [2, 4],
                    shutters: false,
                    cornice: false,
                },
            );
            window(s, &PAINT, f, [0.0, 0.36], lower, PLAIN);
        }
        // The struts in the frieze over the windows.
        for way in [-1.0, 1.0] {
            bar(
                s,
                SHADE,
                f,
                [way * half * 0.9, FLOOR + 2.72],
                [way * half * 0.5, FLOOR + 2.98],
                0.06,
                [0.03, 0.045],
            );
        }
    }
    let (f, half) = SITE.between(CUT[0], CUT[1]);
    siding(s, BOARDS, f, [-half, half], y);
    window(s, &PAINT, f, [0.0, 0.42], upper, PLAIN);
    window(s, &PAINT, f, [0.0, 0.42], lower, PLAIN);
}

fn sides(s: &mut Scene) {
    let y = [FOOT, FLOOR - 0.1, EAVES - 0.3];
    let (upper, lower) = ([40.9, 42.95], [FLOOR + 0.6, FLOOR + 2.6]);
    let east = SITE.right(MAIN[2]);
    siding(s, BOARDS, east, [CUT[1][1], WING[1]], y);
    // The white panel under the chimney, which narrows above.
    slab(s, TRIM, east, [4.75, 5.85], [40.0, 42.0], [0.0, 0.055]);
    slab(s, TRIM, east, [4.95, 5.65], [42.0, EAVES - 0.3], [0.0, 0.055]);
    let short = SITE.facing(WING[1]);
    siding(s, BOARDS, short, [WING[0], WING[2]], y);
    window(s, &PAINT, short, [11.95, 0.5], upper, PLAIN);
    slab(s, TRIM, short, [11.15, 12.25], [FLOOR, FLOOR + 2.8], [0.0, 0.055]);
    leaf(s, short, [11.7, 0.44], [FLOOR, FLOOR + 2.1], WHITE_DOOR);
    panel(
        s,
        M(Mat::Glass),
        short,
        [11.27, 12.13],
        [FLOOR + 2.22, FLOOR + 2.62],
        0.061,
    );
    let wing = SITE.right(WING[2]);
    siding(s, BOARDS, wing, [WING[1], WING[3]], y);
    for v in [8.9, 13.0] {
        window(s, &PAINT, wing, [v, 0.42], upper, PLAIN);
        window(s, &PAINT, wing, [v, 0.42], lower, PLAIN);
    }
    siding(s, BOARDS, SITE.behind(WING[3]), [-WING[2], -BEHIND[2]], y);
    let behind = SITE.right(BEHIND[2]);
    siding(s, BOARDS, behind, [BEHIND[1], BEHIND[3]], y);
    window(s, &PAINT, behind, [17.2, 0.42], upper, PLAIN);
    window(s, &PAINT, behind, [17.2, 0.42], lower, PLAIN);
    let west = SITE.left(MAIN[0]);
    siding(s, BOARDS, west, [-MAIN[3], -MAIN[1]], y);
    for v in [7.2, 12.2, 15.6] {
        window(s, &PAINT, west, [-v, 0.42], upper, PLAIN);
        window(s, &PAINT, west, [-v, 0.42], lower, PLAIN);
    }
    let back = SITE.behind(MAIN[3]);
    siding(s, BOARDS, back, [-BEHIND[2], -MAIN[0]], y);
    for u in [3.4, 6.6, 9.8] {
        window(s, &PAINT, back, [-u, 0.42], upper, PLAIN);
    }
    for u in [3.4, 9.8] {
        window(s, &PAINT, back, [-u, 0.42], lower, PLAIN);
    }
    let ground = map::ground(SITE.at(6.6, MAIN[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-7.15, -6.05],
        [ground - 0.1, ground + 2.2],
        [0.0, 0.055],
    );
    leaf(s, back, [-6.6, 0.45], [ground, ground + 2.08], WHITE_DOOR);
}

fn porches(s: &mut Scene) {
    // Each column stands on a square pedestal as high as the railing.
    for &[u, v] in &COLUMNS {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.18, u + 0.18],
            [FLOOR, FLOOR + 0.8],
            [v - 0.18, v + 0.18],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.21, u + 0.21],
            [FLOOR + 0.8, FLOOR + 0.88],
            [v - 0.21, v + 0.21],
        );
        doric(s, &PAINT, &SITE, [u, v], [FLOOR + 0.88, BEAM[0]], 0.125);
    }
    let [u, v] = [EAST[2] - 0.2, EAST[1] + 0.2];
    SITE.cuboid(s, TRIM, [u - 0.09, u + 0.09], [FLOOR, BEAM[0]], [v - 0.09, v + 0.09]);
    for [a, b] in rails() {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let along = (b - a).normalize() * 0.18;
        balusters(s, TRIM, &SITE, &[(a + along).into(), (b - along).into()], FLOOR);
    }
    // The beam, the moulding over it, and the level roof with its white edge.
    let line = inner(0.3);
    SITE.run(s, TRIM, &line, [-0.12, 0.12], BEAM);
    SITE.run(s, SHADE, &line, [0.12, 0.15], [BEAM[1] - 0.14, BEAM[1] - 0.06]);
    SITE.run(s, TRIM, &PORCH, [-0.2, 0.12], [BEAM[1], 40.0]);
    let around: Vec<[f32; 2]> = PORCH.iter().copied().chain([CUT[1], CUT[0]]).collect();
    fan(s, &around, 40.0, true);
    fan(s, &around, BEAM[1] - 0.1, false);
    SITE.run(s, TRIM, &PORCH, [0.0, 0.03], [FLOOR - 0.2, FLOOR - 0.02]);
    let [u0, v0, u1, v1] = EAST;
    let edge = [[u0, v0 + 0.2], [u1 - 0.2, v0 + 0.2], [u1 - 0.2, v1]];
    SITE.run(s, TRIM, &edge, [-0.1, 0.1], BEAM);
    SITE.run(
        s,
        TRIM,
        &[[u0 + 0.9, v0], [u1, v0], [u1, v1]],
        [-0.2, 0.12],
        [BEAM[1], 40.0],
    );
    let floor = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    SITE.level(s, TRIM, &floor, 40.003, true);
    SITE.level(s, SHADE, &floor, BEAM[1] - 0.104, false);
    // Iron rails on the front steps.
    let ground = map::ground(SITE.at(STEPS, RUN[0]));
    for u in [STEPS - HALF + 0.08, STEPS + HALF - 0.08] {
        iron_rail(s, &SITE, &[[u, ground + 0.15, RUN[0] + 0.3], [u, FLOOR, RUN[1]]]);
    }
}

/// A level sheet over a shape that bulges, from a point in its middle.
fn fan(s: &mut Scene, line: &[[f32; 2]], y: f32, up: bool) {
    let middle = [6.0, 0.5];
    for i in 0..line.len() {
        SITE.level(s, TRIM, &[middle, line[i], line[(i + 1) % line.len()]], y, up);
    }
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM];
    let low = EAVES + 0.02;
    let [u0, v0, u1, v1] = [MAIN[0] - 0.4, MAIN[1] - 0.4, MAIN[2] + 0.4, MAIN[3] + 0.45];
    let (ridge, near) = (5.4, 4.8);
    let mut slope = |corners: &[[f32; 3]]| SITE.slope(s, paint, corners);
    // The main roof, with a cut corner at the front.
    let cut = [[9.68, low, v0], [u1, low, 3.52]];
    slope(&[[u0, low, v0], [u0, low, v1], [ridge, RIDGE, v1], [ridge, RIDGE, near]]);
    slope(&[[u0, low, v0], cut[0], [ridge, RIDGE, near]]);
    slope(&[cut[0], cut[1], [ridge, RIDGE, near]]);
    slope(&[cut[1], [u1, low, v1], [ridge, RIDGE, v1], [ridge, RIDGE, near]]);
    // Over the bay.
    let (tip, peak) = (4.65, 46.05);
    slope(&[[3.35, low, 0.42], [6.15, low, 0.42], [tip, peak, 2.6]]);
    slope(&[[2.1, low, 2.25], [3.35, low, 0.42], [tip, peak, 2.6], [tip, peak, 3.95]]);
    slope(&[[6.15, low, 0.42], [7.2, low, 2.25], [tip, peak, 3.95], [tip, peak, 2.6]]);
    // The lower roofs of the wing: two with a slope on three sides, a level one between them, and the part behind.
    for (a, b, top) in [(WING[1] - 0.4, 11.0, 44.95), (13.9, 16.9, 44.6)] {
        let (middle, end) = ((a + b) / 2.0, WING[2] + if a < 10.0 { 0.4 } else { -0.4 });
        slope(&[[10.6, low, a], [end, low, a], [11.7, top, middle], [10.6, top, middle]]);
        slope(&[[end, low, a], [end, low, b], [11.7, top, middle]]);
        slope(&[[end, low, b], [10.6, low, b], [10.6, top, middle], [11.7, top, middle]]);
    }
    slope(&[
        [10.9, low + 0.06, 16.8],
        [BEHIND[2] + 0.4, low, 16.8],
        [BEHIND[2] + 0.4, low, v1],
        [10.9, low + 0.06, v1],
    ]);
    SITE.level(
        s,
        TRIM,
        &[[10.6, 11.0], [WING[2] + 0.3, 11.0], [WING[2] + 0.3, 14.7], [10.6, 14.7]],
        low + 0.08,
        true,
    );
    // The gable across the house to the east, with a small vent in it.
    SITE.gable(
        s,
        [ROOF, TRIM, TRIM],
        [ridge, 7.0, MAIN[2] + 0.45, 17.0],
        false,
        [low, 47.05],
        0.4,
    );
    slab(
        s,
        C(0x3a3d40),
        SITE.right(MAIN[2] + 0.05),
        [11.75, 12.25],
        [46.0, 46.55],
        [0.0, 0.03],
    );
    // The end of the main roof at the back.
    let f = SITE.behind(MAIN[3]);
    poly(
        s,
        TAUPE,
        f,
        &[
            [-MAIN[2], EAVES - 0.3],
            [-MAIN[0], EAVES - 0.3],
            [-MAIN[0], EAVES + 0.25],
            [-ridge, RIDGE - 0.08],
            [-MAIN[2], EAVES + 0.2],
        ],
        0.005,
    );
    // The high box on the western slope, with a nearly level roof.
    let box_ = [1.75, 4.85, 4.4, 7.05];
    SITE.cuboid(s, TAUPE, [box_[0], box_[2]], [EAVES + 0.3, 46.2], [box_[1], box_[3]]);
    window(s, &PAINT, SITE.left(box_[0]), [-5.95, 0.5], [44.85, 45.9], PLAIN);
    SITE.cuboid(
        s,
        ROOF,
        [box_[0] - 0.25, box_[2] + 0.2],
        [46.2, 46.36],
        [box_[1] - 0.2, box_[3] + 0.2],
    );
    // The mouldings along the eaves, and the boards under them.
    let line = [
        [u0, v1],
        [u0, v0],
        [2.05, v0],
        [3.35, 0.42],
        [6.15, 0.42],
        [7.25, v0],
        [9.68, v0],
        [u1, 3.52],
        [u1, WING[1] - 0.4],
        [WING[2] + 0.4, WING[1] - 0.4],
        [WING[2] + 0.4, WING[3] + 0.4],
        [BEHIND[2] + 0.4, WING[3] + 0.4],
        [BEHIND[2] + 0.4, v1],
    ];
    SITE.run(s, TRIM, &line, [-0.42, 0.04], [EAVES - 0.1, EAVES + 0.01]);
    SITE.run(s, TRIM, &line, [-0.36, -0.28], [EAVES - 0.32, EAVES - 0.1]);
}

#[test]
fn a_visitor_can_climb_to_both_porches() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -12.6],
        [-0.2, -11.6, 14.0, 20.5],
        &[
            ("the left door", [7.45, 1.6], FLOOR),
            ("the right door", [8.75, 1.6], FLOOR),
            ("the western end of the porch", [2.2, 0.6], FLOOR),
            ("the door of the eastern porch", [11.7, 6.6], FLOOR),
            ("the back door", [6.6, 19.2], map::ground(SITE.at(6.6, 19.2))),
        ],
    );
}
