//! 1017 High Street: a yellow wooden house of about 1877 with black shutters and brackets under its eaves, far back on a
//! lawn. A porch with low arches goes round both corners of its front. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-1017.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    high_st_996::fan_palm,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::climb,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, arch_board, balusters, entrance, flight, leaf, pillar, siding, window},
            kit::Model,
            outdoors::shrub,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0511"],
    address: "1017 High St",
    evidence: &[
        Evidence {
            what: "Size, place and height of the main house, its roof and western chimneys, the low wings and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m. Trees hid the southeastern corner",
        },
        Evidence {
            what: "Yellow boards, black shutters, brackets in pairs, windows of the front, porch with arches and balusters that steps out to the east, low part at the eastern end, red door with side lights, steps, shrubs",
            known: Known::Seen,
            from: "Google Street View, November 2017 and June 2023",
        },
        Evidence {
            what: "Pool, gravel yard, drive and dark roofs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "All windows and doors at the sides and the back, the walk between the two flights of steps",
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
    at: Vec2::new(-694.0, 497.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(MAIN), 46.3),
            (SITE.plan(DEEPER), 46.3),
            (SITE.plan([WEST[0], PORCH[1], LEAN[2], REAR[3]]), 41.0),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Mulch, &SITE.plan([0.0, -7.2, 14.8, PORCH[1] + 0.3]), 1);
        s.lay(tile, Mat::Dirt, &SITE.plan(YARD), 1);
        s.lay(tile, Mat::Asphalt, &SITE.outline(&DRIVE), 2);
        s.lay(tile, Mat::RedPaver, &SITE.plan(DECK), 2);
        s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 2);
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-698.02, 512.0, -25.0));

const YELLOW: Ink = C(0xe6d28c);
const TRIM: Ink = C(0xf1efe6);
const SHADE: Ink = C(0xc9c5b6);
const ROOF: Ink = C(0x4b4e52);
const BRICK: Ink = M(Mat::RedBrick);
const BOARDS: [Ink; 4] = [YELLOW, C(0xc9b676), TRIM, BRICK];
const RED: [Ink; 2] = [C(0x6f201d), C(0x511513)];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: C(0x24292a),
};
const PANES: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

/// The front part of the main house, and the wider part behind it.
const MAIN: [f32; 4] = [4.6, -1.9, 12.5, 3.4];
const DEEPER: [f32; 4] = [4.6, 3.4, 13.9, 12.3];
/// The porch: its front with both its corners, its arm along the west, and the part that steps out to the east.
const PORCH: [f32; 4] = [2.2, -4.65, 14.3, -1.9];
const ARM: [f32; 4] = [2.2, -1.9, 4.6, 6.6];
const PASSAGE: [f32; 4] = [12.5, -1.9, 14.3, 0.95];
const STEP_OUT: [f32; 4] = [12.5, 0.95, 18.85, 3.4];
/// The roofed corner between the western arm and the wing there.
const NOOK: [f32; 4] = [-0.6, 4.0, 2.2, 6.6];
const WEST: [f32; 4] = [-2.6, 6.6, 4.6, 12.3];
const EAST: [f32; 4] = [13.9, 3.4, 19.3, 15.6];
/// The flat low part at the end of the eastern wing.
const LEAN: [f32; 4] = [19.3, 6.3, 22.6, 12.7];
const RANGE: [f32; 4] = [5.4, 12.3, 13.9, 15.6];
const REAR: [f32; 4] = [-0.6, 12.3, 5.4, 26.6];
/// Below the lowest ground at the house.
const FOOT: f32 = 33.6;
const FLOOR: f32 = 36.1;
const EAVES: f32 = 44.25;
/// The tops of the walls of the low parts.
const LOW: f32 = 39.6;
/// The posts of the porch along its front, in along the western arm, and along the front of the part that steps out.
const POSTS: [f32; 6] = [2.35, 4.72, 7.09, 9.46, 11.83, 14.15];
const FRONT: f32 = -4.5;
const DEEP: [f32; 4] = [FRONT, -1.7, 1.1, 4.15];
const OUT: [f32; 3] = [POSTS[5], 16.4, 18.7];
const OUT_FRONT: f32 = 1.1;
const DOOR: f32 = 10.9;
/// Middle of the steps of the porch, and how far they run out.
const STEPS: f32 = 10.65;
const RUN: f32 = 2.1;
const WALK: [f32; 4] = [10.5, -17.5, 11.9, -6.7];
/// The steps up the bank from the pavement: their middle, and place and height of foot and head.
const STAIR: f32 = 11.2;
const CLIMB: [[f32; 2]; 2] = [[-21.2, 33.3], [-17.6, 34.15]];
const DRIVE: [[f32; 2]; 11] = [
    [21.8, -23.0],
    [22.8, -18.9],
    [23.2, -11.4],
    [23.4, 12.0],
    [23.5, 26.0],
    [23.0, 33.0],
    [26.0, 33.0],
    [26.5, 12.0],
    [25.9, -9.5],
    [25.9, -19.5],
    [26.1, -23.1],
];
const YARD: [f32; 4] = [6.5, 17.4, 21.8, 33.2];
const DECK: [f32; 4] = [13.0, 33.6, 21.2, 46.6];
const POOL: [f32; 4] = [14.7, 35.0, 19.3, 45.0];

/// The small palm by the steps.
const PALM: [f32; 2] = [9.15, -6.4];
/// `[u, v, size]` of the clipped shrubs before the porch.
const SHRUBS: [[f32; 3]; 6] = [
    [1.2, -6.2, 0.75],
    [2.7, -6.2, 0.6],
    [4.6, -6.2, 0.65],
    [6.0, -6.2, 0.65],
    [7.6, -6.3, 0.75],
    [13.6, -6.3, 0.7],
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [MAIN, DEEPER] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    for part in [WEST, RANGE, REAR, EAST] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, LOW - 0.05);
    }
    m.solid(Mat::Trim, SITE.plan(LEAN), FOOT, 39.05);
    let [u0, v0, u1, v1] = PORCH;
    let [u2, v2, u3, v3] = STEP_OUT;
    for (r, base) in [
        (PORCH, [u0 + 0.03, v0 + 0.03, u1 - 0.03, v1]),
        (ARM, [u0 + 0.03, v1, ARM[2], ARM[3]]),
        (PASSAGE, [u2, v1, u1 - 0.03, v2 + 0.03]),
        (STEP_OUT, [u2, v2 + 0.03, u3 - 0.03, v3]),
        (NOOK, [NOOK[0] + 0.03, NOOK[1] + 0.03, u0 + 0.03, NOOK[3]]),
    ] {
        m.floor(SITE.plan(r), FLOOR, 0.16, Mat::Slate, Mat::Pine);
        m.solid(Mat::RedBrick, SITE.plan(base), FOOT, FLOOR - 0.15);
    }
    let (foot, head) = (SITE.at(STEPS, v0 - RUN), SITE.at(STEPS, v0));
    flight(&mut m, foot, head, 2.05, [map::ground(foot), FLOOR], Mat::Trim);
    climb(&mut m, &SITE, STAIR, 1.3, CLIMB, Mat::Concrete);
    m
});

/// The lines of the porch from post to post, each from left to right as seen from outside.
fn bays() -> Vec<[[f32; 2]; 2]> {
    let mut all: Vec<_> = POSTS.windows(2).map(|w| [[w[0], FRONT], [w[1], FRONT]]).collect();
    all.extend(DEEP.windows(2).map(|w| [[POSTS[0], w[1]], [POSTS[0], w[0]]]));
    all.extend([[FRONT, -1.7], [-1.7, OUT_FRONT]].map(|[a, b]| [[POSTS[5], a], [POSTS[5], b]]));
    all.extend(OUT.windows(2).map(|w| [[w[0], OUT_FRONT], [w[1], OUT_FRONT]]));
    all.push([[OUT[2], OUT_FRONT], [OUT[2], STEP_OUT[3]]]);
    let corner = [NOOK[0] + 0.15, DEEP[3]];
    all.push([corner, [POSTS[0], DEEP[3]]]);
    all.push([[corner[0], NOOK[3]], corner]);
    all
}

/// Those with a railing: all but the one with the steps.
fn railed() -> impl Iterator<Item = [[f32; 2]; 2]> {
    bays()
        .into_iter()
        .filter(|[a, b]| a[1] != b[1] || a[1] != FRONT || STEPS < a[0] || STEPS > b[0])
}

fn posts() -> Vec<[f32; 2]> {
    let mut all: Vec<_> = POSTS.iter().map(|&u| [u, FRONT]).collect();
    all.extend(DEEP[1..].iter().map(|&v| [POSTS[0], v]));
    all.push([POSTS[5], -1.7]);
    all.extend(OUT.map(|u| [u, OUT_FRONT]));
    all.push([NOOK[0] + 0.15, DEEP[3]]);
    all
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    house(s);
    wings(s);
    porch(s);
    roofs(s);
    for [u, v, size] in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
    fan_palm(s, SITE.at(PALM[0], PALM[1]), 2.4);
    pool(s);
}

fn house(s: &mut Scene) {
    let (low, high) = ([FLOOR + 0.12, FLOOR + 2.75], [41.3, 43.25]);
    let y = [FLOOR - 0.1, FLOOR, EAVES - 0.3];
    let above = [LOW, LOW + 0.1, EAVES - 0.3];
    let front = SITE.facing(MAIN[1]);
    siding(s, BOARDS, front, [MAIN[0], MAIN[2]], y);
    for u in [6.05, 8.55, 11.05] {
        window(s, &PAINT, front, [u, 0.5], high, PANES);
    }
    for u in [6.05, 8.45] {
        window(s, &PAINT, front, [u, 0.52], low, PANES);
    }
    entrance(s, &PAINT, front, DOOR, [FLOOR, FLOOR + 2.2], RED);
    let (east, west) = (SITE.right(MAIN[2]), SITE.left(MAIN[0]));
    siding(s, BOARDS, east, [MAIN[1], MAIN[3]], y);
    window(s, &PAINT, east, [0.7, 0.5], high, PANES);
    window(s, &PAINT, east, [0.7, 0.5], low, PANES);
    siding(s, BOARDS, west, [-DEEPER[3], -MAIN[1]], y);
    for v in [0.7, 5.0, 10.4] {
        window(s, &PAINT, west, [-v, 0.5], high, PANES);
    }
    window(s, &PAINT, west, [-1.5, 0.5], low, PANES);
    // The wider part behind, over the roofs of the wings.
    let (step, far, back) = (SITE.facing(DEEPER[1]), SITE.right(DEEPER[2]), SITE.behind(DEEPER[3]));
    siding(s, BOARDS, step, [MAIN[2], DEEPER[2]], y);
    siding(s, BOARDS, far, [DEEPER[1], DEEPER[3]], above);
    siding(s, BOARDS, back, [-DEEPER[2], -DEEPER[0]], above);
    for v in [5.6, 10.2] {
        window(s, &PAINT, far, [v, 0.5], high, PANES);
    }
    for u in [-11.6, -7.0] {
        window(s, &PAINT, back, [u, 0.5], high, PANES);
    }
    // The board under the eaves and the brackets on it, two by two.
    for (f, [a, b]) in [
        (front, [MAIN[0], MAIN[2]]),
        (east, [MAIN[1], MAIN[3]]),
        (west, [-DEEPER[3], -MAIN[1]]),
        (step, [MAIN[2], DEEPER[2]]),
        (far, [DEEPER[1], DEEPER[3]]),
        (back, [-DEEPER[2], -DEEPER[0]]),
    ] {
        slab(s, TRIM, f, [a, b], [EAVES - 0.3, EAVES - 0.04], [0.0, 0.06]);
        let count = ((b - a) / 1.63).round() as usize;
        for i in 0..=count {
            let at = a + 0.25 + (b - a - 0.5) * i as f32 / count as f32;
            for u in [at - 0.13, at + 0.13] {
                slab(
                    s,
                    TRIM,
                    f,
                    [u - 0.045, u + 0.045],
                    [EAVES - 0.22, EAVES - 0.05],
                    [0.06, 0.48],
                );
                slab(
                    s,
                    TRIM,
                    f,
                    [u - 0.045, u + 0.045],
                    [EAVES - 0.55, EAVES - 0.22],
                    [0.06, 0.2],
                );
            }
        }
    }
}

fn wings(s: &mut Scene) {
    let y = [FOOT, FLOOR - 0.1, LOW - 0.04];
    let glass = [FLOOR + 0.7, FLOOR + 2.6];
    // The western wing, of which the front stands partly under the roof of the nook and of the porch.
    let front = SITE.facing(WEST[1]);
    siding(s, BOARDS, front, [WEST[0], WEST[2]], y);
    window(s, &PAINT, front, [-1.5, 0.45], glass, PLAIN);
    window(s, &PAINT, front, [0.9, 0.45], glass, PLAIN);
    let west = SITE.left(WEST[0]);
    siding(s, BOARDS, west, [-WEST[3], -WEST[1]], y);
    window(s, &PAINT, west, [-10.2, 0.45], glass, PLAIN);
    siding(s, BOARDS, SITE.behind(WEST[3]), [-REAR[0], -WEST[0]], y);
    // The eastern wing, and the low part at its end.
    let front = SITE.facing(EAST[1]);
    siding(s, BOARDS, front, [EAST[0], EAST[2]], y);
    for u in [15.3, 17.6] {
        window(s, &PAINT, front, [u, 0.42], [FLOOR + 0.12, FLOOR + 2.7], PANES);
    }
    let east = SITE.right(EAST[2]);
    siding(s, BOARDS, east, [EAST[1], LEAN[1]], y);
    siding(s, BOARDS, east, [LEAN[3], EAST[3]], y);
    let base = [BOARDS[0], BOARDS[1], TRIM, C(0xcfcabd)];
    let y_lean = [FOOT, FLOOR - 0.3, 39.05];
    siding(s, base, SITE.facing(LEAN[1]), [LEAN[0], LEAN[2]], y_lean);
    siding(s, base, SITE.right(LEAN[2]), [LEAN[1], LEAN[3]], y_lean);
    siding(s, base, SITE.behind(LEAN[3]), [-LEAN[2], -LEAN[0]], y_lean);
    window(
        s,
        &PAINT,
        SITE.right(LEAN[2]),
        [9.5, 0.45],
        [FLOOR + 0.8, FLOOR + 2.4],
        PLAIN,
    );
    // The range along the back, and the wing that runs out from it.
    let back = SITE.behind(RANGE[3]);
    siding(s, BOARDS, back, [-EAST[2], -RANGE[0]], y);
    for u in [-17.4, -14.2, -7.6] {
        window(s, &PAINT, back, [u, 0.45], glass, PLAIN);
    }
    let ground = map::ground(SITE.at(10.6, RANGE[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-11.15, -10.05],
        [ground - 0.1, ground + 2.15],
        [0.0, 0.055],
    );
    leaf(s, back, [-10.6, 0.45], [ground, ground + 2.05], RED);
    let (east, west, back) = (SITE.right(REAR[2]), SITE.left(REAR[0]), SITE.behind(REAR[3]));
    siding(s, BOARDS, east, [RANGE[3], REAR[3]], y);
    siding(s, BOARDS, west, [-REAR[3], -WEST[3]], y);
    siding(s, BOARDS, back, [-REAR[2], -REAR[0]], y);
    for v in [18.0, 21.2, 24.4] {
        window(s, &PAINT, east, [v, 0.42], glass, PLAIN);
        window(s, &PAINT, west, [-v, 0.42], glass, PLAIN);
    }
    window(s, &PAINT, back, [-2.4, 0.42], glass, PLAIN);
}

fn porch(s: &mut Scene) {
    let (spring, beam) = (LOW - 0.72, LOW - 0.18);
    for [u, v] in posts() {
        pillar(s, &PAINT, &SITE, [u, v], [FLOOR, spring + 0.1], 0.1);
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.08, u + 0.08],
            [spring + 0.1, beam],
            [v - 0.08, v + 0.08],
        );
    }
    for [a, b] in bays() {
        let (f, half) = SITE.between(a, b);
        arch_board(s, [TRIM, SHADE], f, [0.09 - half, half - 0.09], [spring, 0.36, beam]);
    }
    for [a, b] in railed() {
        let along = (Vec2::from(b) - Vec2::from(a)).normalize() * 0.1;
        balusters(
            s,
            TRIM,
            &SITE,
            &[(Vec2::from(a) + along).into(), (Vec2::from(b) - along).into()],
            FLOOR,
        );
    }
    // The beam over the arches, and the white edge of the floor.
    let corner = [NOOK[0] + 0.15, DEEP[3]];
    let line = [
        [corner[0], NOOK[3]],
        corner,
        [POSTS[0], corner[1]],
        [POSTS[0], FRONT],
        [POSTS[5], FRONT],
        [POSTS[5], OUT_FRONT],
        [OUT[2], OUT_FRONT],
        [OUT[2], STEP_OUT[3]],
    ];
    SITE.run(s, TRIM, &line, [-0.12, 0.12], [beam, LOW]);
    SITE.run(s, TRIM, &line, [0.15, 0.18], [FLOOR - 0.28, FLOOR - 0.02]);
    // White blocks at the foot of the steps.
    let v0 = PORCH[1];
    for u in [STEPS - 1.15, STEPS + 1.15] {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.12, u + 0.12],
            [FOOT + 0.8, map::ground(SITE.at(u, v0 - RUN)) + 0.32],
            [v0 - RUN, v0 - RUN + 0.5],
        );
    }
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM];
    let mut slope = |corners: &[[f32; 3]]| SITE.slope(s, paint, corners);
    // The main roof: five slopes and a small sixth where the house widens, up to one ridge.
    let (low, top, ridge) = (EAVES + 0.04, 46.2, 8.9);
    let [a, b, c, d, e, g] = [
        [MAIN[0] - 0.65, MAIN[1] - 0.65],
        [MAIN[2] + 0.65, MAIN[1] - 0.65],
        [MAIN[2] + 0.65, DEEPER[1] - 0.65],
        [DEEPER[2] + 0.65, DEEPER[1] - 0.65],
        [DEEPER[2] + 0.65, DEEPER[3] + 0.65],
        [MAIN[0] - 0.65, DEEPER[3] + 0.65],
    ];
    let eave = |[u, v]: [f32; 2]| [u, low, v];
    let peak = |v: f32| [ridge, top, v];
    slope(&[eave(g), eave(a), peak(2.0), peak(8.2)]);
    slope(&[eave(a), eave(b), peak(2.0)]);
    slope(&[eave(b), eave(c), peak(4.5), peak(2.0)]);
    slope(&[eave(c), eave(d), peak(4.5)]);
    slope(&[eave(d), eave(e), peak(8.2), peak(4.5)]);
    slope(&[eave(e), eave(g), peak(8.2)]);
    // The porch: its front, both its sides and the part that steps out, which is one roof with the wing behind it.
    let edge = LOW + 0.1;
    let [u0, v0, u1, v1] = [PORCH[0] - 0.25, PORCH[1] - 0.25, PORCH[2] + 0.25, PORCH[3]];
    let (step, out, back) = (STEP_OUT[1] - 0.25, EAST[2] + 0.35, EAST[3] + 0.35);
    let wall = 40.3;
    slope(&[[u0, edge, v0], [u1, edge, v0], [MAIN[2], wall, v1], [MAIN[0], wall, v1]]);
    slope(&[
        [u0, edge, v0],
        [MAIN[0], wall, v1],
        [MAIN[0], wall, WEST[1]],
        [u0, edge, WEST[1]],
    ]);
    slope(&[
        [u1, edge, v0],
        [u1, edge, step],
        [MAIN[2], wall, step],
        [MAIN[2], wall, v1],
    ]);
    let (flat, height) = ([MAIN[2], 5.0, 16.0, 11.4], 40.9);
    slope(&[
        [MAIN[2], edge, step],
        [out, edge, step],
        [flat[2], height, flat[1]],
        [MAIN[2], height, flat[1]],
    ]);
    slope(&[
        [out, edge, step],
        [out, edge, back],
        [flat[2], height, flat[3]],
        [flat[2], height, flat[1]],
    ]);
    slope(&[
        [DEEPER[2], height, flat[1]],
        [flat[2], height, flat[1]],
        [flat[2], height, flat[3]],
        [DEEPER[2], height, flat[3]],
    ]);
    slope(&[
        [DEEPER[2], edge, back],
        [out, edge, back],
        [flat[2], height, flat[3]],
        [DEEPER[2], height, flat[3]],
    ]);
    // The range behind goes on with the same slope as far as the rear wing.
    let at_wall = height - (height - edge) * (RANGE[1] - flat[3]) / (back - flat[3]);
    slope(&[
        [2.4, edge, back],
        [DEEPER[2], edge, back],
        [DEEPER[2], at_wall, RANGE[1]],
        [2.4, at_wall, RANGE[1]],
    ]);
    slope(&[
        [LEAN[0], 39.42, LEAN[1] - 0.3],
        [LEAN[2] + 0.35, 39.12, LEAN[1] - 0.3],
        [LEAN[2] + 0.35, 39.12, LEAN[3] + 0.3],
        [LEAN[0], 39.42, LEAN[3] + 0.3],
    ]);
    // The nook, and the western wing with a slope to the west and one to the front.
    slope(&[
        [NOOK[0] - 0.25, edge - 0.03, NOOK[1] - 0.25],
        [u0, edge - 0.03, NOOK[1] - 0.25],
        [u0, edge, WEST[1] - 0.05],
        [NOOK[0] - 0.25, edge, WEST[1] - 0.05],
    ]);
    let (west, front, rear, crown) = (WEST[0] - 0.35, WEST[1] - 0.05, WEST[3] + 0.3, 40.85);
    slope(&[
        [west, edge + 0.02, rear],
        [west, edge + 0.02, front],
        [2.4, crown, 9.8],
        [2.4, crown, rear],
    ]);
    slope(&[
        [west, edge + 0.02, front],
        [WEST[2], edge + 0.02, front],
        [WEST[2], crown, 9.8],
        [2.4, crown, 9.8],
    ]);
    slope(&[
        [2.4, crown, 9.8],
        [WEST[2], crown, 9.8],
        [WEST[2], crown, rear],
        [2.4, crown, rear],
    ]);
    // The mouldings along the eaves.
    SITE.run(
        s,
        TRIM,
        &[[g[0], g[1]], a, b, c, d, e, g],
        [-0.04, 0.05],
        [EAVES - 0.1, EAVES + 0.03],
    );
    SITE.level(s, TRIM, &[a, b, [b[0], g[1]], g], EAVES - 0.02, false);
    SITE.level(s, TRIM, &[c, d, e, [c[0], e[1]]], EAVES - 0.02, false);
    let line = [
        [NOOK[0] - 0.25, WEST[1]],
        [NOOK[0] - 0.25, NOOK[1] - 0.25],
        [u0, NOOK[1] - 0.25],
        [u0, v0],
        [u1, v0],
        [u1, step],
        [out, step],
        [out, back],
        [REAR[2] + 0.4, back],
    ];
    SITE.run(s, TRIM, &line, [-0.16, 0.03], [LOW, LOW + 0.07]);
    let [u0, v0, u1, v1] = REAR;
    SITE.gable(
        s,
        [ROOF, TRIM, YELLOW],
        [u0 - 0.35, v0 + 0.02, u1 + 0.35, v1 + 0.35],
        true,
        [LOW + 0.05, 40.75],
        0.35,
    );
    // The capped vent on the ridge, and the chimneys.
    let p = SITE.at(ridge, 3.2);
    drum(s, C(0x2d2f31), [p.x, p.y], (46.0, 0.2), (46.7, 0.17), 10, 0.0);
    drum(s, C(0x2d2f31), [p.x, p.y], (46.7, 0.33), (46.9, 0.2), 10, 0.0);
    SITE.chimney(s, BRICK, [5.4, 8.0], [0.5, 0.38], [44.3, 47.8]);
    SITE.chimney(s, BRICK, [-2.1, 7.6], [0.34, 0.34], [39.6, 41.7]);
}

fn pool(s: &mut Scene) {
    let [u0, v0, u1, v1] = POOL;
    let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    for r in [
        [u0 - 0.3, v0 - 0.3, u1 + 0.3, v0],
        [u0 - 0.3, v1, u1 + 0.3, v1 + 0.3],
        [u0 - 0.3, v0, u0, v1],
        [u1, v0, u1 + 0.3, v1],
    ] {
        SITE.cuboid(s, C(0xd9d2c8), [r[0], r[2]], [y - 0.4, y + 0.16], [r[1], r[3]]);
    }
    SITE.level(
        s,
        C(0x4fb4cf),
        &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        y + 0.08,
        true,
    );
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -22.5],
        [-3.6, -20.5, 22.4, 23.0],
        &[
            ("the door", [DOOR, -2.6], FLOOR),
            ("the western corner of the porch", [0.8, 5.4], FLOOR),
            ("the eastern end of the porch", [17.6, 2.3], FLOOR),
            ("the back door", [10.6, 16.8], map::ground(SITE.at(10.6, 16.8))),
        ],
    );
}
