//! The outsides of the wings: the porches and windows on High Street, the sides of the yard, and what stands on the roofs.

use std::f32::consts::PI;

use super::walls::{soldiers, spandrels, stone};
use super::*;
use crate::city::world::{outdoors, yard as things};

/// A flight of steps outside, with the ground cut away under it.
pub struct Stair {
    u: f32,
    half: f32,
    foot: f32,
    head: f32,
    pub low: f32,
    high: f32,
    brick: bool,
}

impl Stair {
    pub const fn plan(&self) -> [f32; 4] {
        [self.u - self.half, self.foot, self.u + self.half, self.head]
    }

    /// The low wall beside the steps, in four parts: the plan and the top of each.
    fn kerb(&self, way: f32) -> [([f32; 4], f32); 4] {
        let side = self.u + way * (self.half + 0.16);
        [0.0f32, 0.25, 0.5, 0.75].map(|t| {
            let v = |t: f32| self.foot + (self.head - self.foot) * t;
            (
                [side - 0.16, v(t), side + 0.16, v(t + 0.25)],
                self.low + (self.high - self.low) * (t + 0.25) + 0.12,
            )
        })
    }
}

const fn stair(u: f32, half: f32, [foot, head]: [f32; 2], [low, high]: [f32; 2], brick: bool) -> Stair {
    Stair {
        u,
        half,
        foot,
        head,
        low,
        high,
        brick,
    }
}

pub const STAIRS: &[Stair] = &[
    stair(17.3, 1.45, [-7.9, -5.9], [30.17, 31.22], true),
    stair(44.4, 1.3, [-8.6, -6.7], [29.42, 30.33], false),
    stair(44.4, 1.3, [-5.4, -3.5], [30.45, 31.34], false),
    stair(71.7, 1.3, [-9.7, -7.5], [28.47, 29.42], false),
    stair(71.7, 1.3, [-5.8, -3.3], [29.52, LOW_FLOOR], false),
];

/// The front of the western porch, and of its part with the gable; and the front of the eastern porch.
const PORCH: f32 = -1.6;
const GABLE: f32 = -1.95;
const EAST: f32 = -3.3;
const GABLE_U: [f32; 2] = [14.3, 20.2];
const ARCH: Gap = Gap {
    u: 17.3,
    half: 1.45,
    foot: HIGH_FLOOR,
    spring: 33.1,
    rise: 1.45,
};
/// The framed openings of the two porches: their middles, half their width, and their top.
const WEST_OPENINGS: [f32; 3] = [2.75, 7.1, 11.5];
const EAST_OPENINGS: [f32; 3] = [71.9, 76.7, 81.4];
const HALF: f32 = 1.5;
const WEST_TOP: f32 = 34.1;
const EAST_TOP: f32 = 33.75;
/// The opening in the eastern side of the eastern porch.
const SIDE: [f32; 2] = [-2.7, -0.6];

/// The pairs of windows on High Street, and on the southern side of the yard.
const FRONT_PAIRS: [f32; 9] = [26.9, 32.0, 37.0, 42.0, 46.9, 51.8, 56.7, 61.5, 66.4];
const YARD_PAIRS: [f32; 5] = [27.9, 33.1, 38.3, 43.5, 48.7];
/// The piers of the two porches, and the pots beside the arch.
const WEST_PIERS: [f32; 3] = [0.55, 4.92, 9.3];
const GABLE_PIERS: [f32; 2] = [GABLE_U[0] + 0.38, GABLE_U[1] - 0.38];
const EAST_PIERS: [f32; 4] = [70.0, 74.3, 79.05, 83.75];
const POTS: [f32; 2] = [ARCH.u - 2.35, ARCH.u + 2.35];

fn between(pairs: &'static [f32]) -> impl Iterator<Item = f32> {
    pairs.windows(2).map(|w| (w[0] + w[1]) / 2.0)
}

fn front_piers() -> impl Iterator<Item = f32> {
    between(&FRONT_PAIRS).chain([24.55, 68.95])
}

fn yard_piers() -> impl Iterator<Item = f32> {
    between(&YARD_PAIRS).chain([25.2, 51.3])
}

/// The gabled door of the yard, and the small part with a door in its south-eastern corner.
const YARD_DOOR: f32 = 21.3;
const CORNER: [f32; 4] = [58.4, 18.31, 61.29, 20.8];

/// The wings' machines on their roofs: where, and the height of the roof.
const MACHINES: &[([f32; 2], f32)] = &[
    ([24.5, 6.2], 35.5),
    ([35.7, 6.2], 35.5),
    ([44.3, 6.0], 35.5),
    ([54.2, 6.0], 35.5),
    ([64.0, 6.0], 35.5),
    ([18.0, 12.7], 35.5),
    ([36.5, 16.0], 35.5),
    ([46.5, 16.0], 35.5),
    ([57.5, 16.0], 35.5),
    ([67.0, 27.5], 35.5),
    ([7.0, 8.5], 36.6),
    ([7.0, 14.0], 36.6),
    ([7.0, 20.0], 36.6),
    ([7.0, 27.0], 36.6),
    ([75.0, 12.5], 35.4),
    ([78.7, 7.7], 35.4),
    ([-2.5, 83.5], 34.65),
    ([3.6, 84.5], 34.65),
    ([-2.7, 71.5], 34.65),
    ([2.2, 71.5], 34.65),
    ([44.5, 62.0], 35.8),
];

pub fn build(m: &mut Model) {
    // A straight front that faces the street, `THICK` deep behind `v`.
    let front = |m: &mut Model, [u0, u1]: [f32; 2], v: f32, [low, high]: [f32; 2], cuts: &[[f32; 4]]| {
        let cuts: Vec<_> = cuts.iter().map(|c| [c[0] - u0, c[1] - u0, c[2] - 0.01, c[3]]).collect();
        m.wall(
            Mat::OrangeBrick,
            SITE.at(u0, v + THICK / 2.0),
            SITE.at(u1, v + THICK / 2.0),
            THICK,
            low,
            high,
            &cuts,
        );
    };
    let holes = |all: [f32; 3], foot: f32, top: f32| all.map(|u| [u - HALF, u + HALF, foot, top]);
    front(
        m,
        [0.2, GABLE_U[0]],
        PORCH,
        [30.0, 36.1],
        &holes(WEST_OPENINGS, HIGH_FLOOR, WEST_TOP),
    );
    front(
        m,
        GABLE_U,
        GABLE,
        [30.0, 36.1],
        &[[ARCH.u - ARCH.half, ARCH.u + ARCH.half, HIGH_FLOOR, ARCH.top()]],
    );
    // The second of these closes the porch between its own side and the wing, which begins farther east.
    for plan in [
        [0.2, PORCH + THICK, 0.5, 2.4],
        [0.5, 2.1, WEST_WALL + 0.01, 2.4],
        [GABLE_U[0], GABLE + THICK, GABLE_U[0] + 0.3, PORCH + THICK],
        [GABLE_U[1] - 0.3, GABLE + THICK, GABLE_U[1], -0.3],
    ] {
        m.solid(Mat::OrangeBrick, SITE.plan(plan), 30.0, 36.1);
    }
    m.solid(Mat::Trim, SITE.plan([0.5, PORCH + THICK, 19.99, 2.39]), 34.7, 35.5);
    m.show(Mat::Shingle, SITE.plan([0.5, PORCH + THICK, 19.99, 2.39]), 35.5, 35.53);
    front(
        m,
        [69.7, 84.1],
        EAST,
        [27.9, 35.7],
        &holes(EAST_OPENINGS, LOW_FLOOR, EAST_TOP),
    );
    m.solid(
        Mat::OrangeBrick,
        SITE.plan([69.7, EAST + THICK, 70.0, -0.3]),
        28.3,
        35.7,
    );
    m.wall(
        Mat::OrangeBrick,
        SITE.at(83.95, EAST + THICK),
        SITE.at(83.95, 0.0),
        THICK,
        27.9,
        35.7,
        &[[
            SIDE[0] - EAST - THICK,
            SIDE[1] - EAST - THICK,
            LOW_FLOOR - 0.01,
            EAST_TOP,
        ]],
    );
    m.solid(Mat::Trim, SITE.plan([70.0, EAST + THICK, 83.8, -0.01]), 34.3, 35.4);
    m.show(Mat::Trim, SITE.plan([70.0, EAST + THICK, 83.8, -0.01]), 35.4, 35.43);
    m.solid(Mat::OrangeBrick, SITE.plan(CORNER), 30.5, 34.2);
    m.show(
        Mat::Trim,
        SITE.plan([CORNER[0] - 0.15, CORNER[1], CORNER[2], CORNER[3] + 0.15]),
        34.2,
        34.45,
    );
    for stair in STAIRS {
        let (foot, head) = (SITE.at(stair.u, stair.foot), SITE.at(stair.u, stair.head));
        let mat = if stair.brick { Mat::BrownShingle } else { Mat::Concrete };
        let wide = 2.0 * stair.half;
        m.floor(SITE.plan(stair.plan()), stair.low - 0.4, 0.1, mat, mat);
        outdoors::steps(m, foot, head, wide, [stair.low, stair.high], mat);
        for way in [-1.0, 1.0] {
            let u = stair.u + way * (stair.half - 0.12);
            outdoors::handrail(
                m,
                SITE.at(u, stair.foot),
                SITE.at(u, stair.head),
                [stair.low, stair.high],
                Mat::Metal,
            );
            // Low walls beside the steps, as high as a kerb over them.
            for (plan, top) in stair.kerb(way) {
                m.show(
                    if stair.brick {
                        Mat::BrownShingle
                    } else {
                        Mat::OrangeBrick
                    },
                    SITE.plan(plan),
                    stair.low - 0.8,
                    top,
                );
            }
        }
    }
    m.light(SITE.at(ARCH.u, 0.6), 34.5, 12_000.0, 7.0);
    m.light(SITE.at(76.7, -1.5), 34.1, 10_000.0, 8.0);
}

/// A window with a pale frame, dark panes, and stone over and under it.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], [across, up]: [usize; 2]) {
    slab(s, FRAME, f, [u - half, u + half], [low, high], [-0.02, 0.035]);
    let (w, h) = (2.0 * half / across as f32, (high - low) / up as f32);
    for i in 0..across {
        for j in 0..up {
            let (x, y) = (u - half + w * i as f32, low + h * j as f32);
            slab(
                s,
                PANES,
                f,
                [x + 0.045, x + w - 0.045],
                [y + 0.045, y + h - 0.045],
                [-0.02, 0.045],
            );
        }
    }
    slab(
        s,
        STONE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [high, high + 0.25],
        [-0.02, 0.06],
    );
    slab(
        s,
        STONE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [low - 0.12, low],
        [-0.02, 0.08],
    );
}

/// A pair of glass doors that does not open, with panes over it.
fn glass_doors(s: &mut Scene, f: Face, u: f32, floor: f32, top: f32) {
    slab(s, FRAME, f, [u - 1.25, u + 1.25], [floor, top], [-0.02, 0.03]);
    for (a, b) in [(-1.2, -0.96), (-0.9, -0.04), (0.04, 0.9), (0.96, 1.2)] {
        slab(
            s,
            PANES,
            f,
            [u + a, u + b],
            [floor + if a.abs() < 0.95 { 0.24 } else { 0.06 }, floor + 2.1],
            [-0.02, 0.04],
        );
        slab(s, PANES, f, [u + a, u + b], [floor + 2.18, top - 0.06], [-0.02, 0.04]);
    }
    for x in [-0.12, 0.12] {
        slab(
            s,
            STEEL,
            f,
            [u + x - 0.015, u + x + 0.015],
            [floor + 0.85, floor + 1.35],
            [0.04, 0.08],
        );
    }
}

/// A flat pier of brick with a foot and a head of pale stone.
fn pier(s: &mut Scene, f: Face, u: f32, foot: f32, top: f32) {
    slab(s, BRICK, f, [u - 0.24, u + 0.24], [foot, top], [-0.02, 0.11]);
    slab(
        s,
        STONE,
        f,
        [u - 0.36, u + 0.36],
        [foot - 0.4, foot + 0.22],
        [-0.02, 0.22],
    );
    slab(
        s,
        STONE,
        f,
        [u - 0.31, u + 0.31],
        [foot + 0.22, foot + 1.15],
        [-0.02, 0.17],
    );
    slab(
        s,
        STONE,
        f,
        [u - 0.36, u + 0.36],
        [foot + 1.15, foot + 1.28],
        [-0.02, 0.21],
    );
    slab(s, STONE, f, [u - 0.32, u + 0.32], [top - 0.7, top - 0.3], [-0.02, 0.18]);
    slab(s, STONE, f, [u - 0.4, u + 0.4], [top - 0.3, top + 0.12], [-0.2, 0.25]);
}

/// A dark lamp like a bell on an arm.
fn lamp(s: &mut Scene, f: Face, u: f32, y: f32) {
    slab(s, DARK, f, [u - 0.06, u + 0.06], [y - 0.1, y + 0.16], [0.0, 0.05]);
    slab(s, DARK, f, [u - 0.02, u + 0.02], [y + 0.08, y + 0.12], [0.0, 0.42]);
    let at = f.p(u, y, 0.42);
    lathe(
        s,
        DARK,
        [at.x, at.z],
        &[(y - 0.28, 0.17), (y - 0.1, 0.09), (y + 0.06, 0.05)],
        10,
        0.0,
    );
    drum(
        s,
        M(Mat::SignGlow),
        [at.x, at.z],
        (y - 0.29, 0.01),
        (y - 0.27, 0.1),
        8,
        0.0,
    );
}

/// A low gable over a front: brick, with a pale edge along its slopes.
fn gable(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], deep: f32) {
    prism(
        s,
        BRICK,
        f,
        &[[u - half, low], [u + half, low], [u, high]],
        [-deep, 0.0],
    );
    for way in [-1.0, 1.0] {
        bar(
            s,
            STONE,
            f,
            [u + way * (half + 0.05), low + 0.02],
            [u, high + 0.04],
            0.24,
            [-deep - 0.05, 0.08],
        );
    }
}

/// The curved gable of the gym's building, with a flat middle and a round grille.
pub fn crown(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], deep: f32) {
    let line = [
        [u - half, low],
        [u - half * 0.62, low + (high - low) * 0.18],
        [u - half * 0.3, high - 0.12],
        [u, high],
        [u + half * 0.3, high - 0.12],
        [u + half * 0.62, low + (high - low) * 0.18],
        [u + half, low],
    ];
    prism(s, BRICK, f, &line, [-deep, 0.0]);
    for pair in line.windows(2) {
        bar(s, STONE, f, pair[0], pair[1], 0.2, [-deep - 0.04, 0.07]);
    }
    disc(s, C(0xe3dfd2), f, [u, low - 0.15], 0.48, 0.03);
    ring(s, STONE, f, [u, low - 0.15], 0.46, 0.6, [0.0, 0.06]);
    for i in 0..5 {
        let y = low - 0.47 + 0.16 * i as f32;
        let wide = (0.44f32 * 0.44 - (y - low + 0.15).powi(2)).max(0.0).sqrt();
        slab(
            s,
            C(0xa9a69c),
            f,
            [u - wide, u + wide],
            [y - 0.015, y + 0.015],
            [0.03, 0.05],
        );
    }
}

pub fn draw(s: &mut Scene) {
    high_street(s);
    eastern_porch(s);
    round_the_yard(s);
    gym_fronts(s);
    // The two sides of the white-roofed hall that no photo shows from close by.
    let east = SITE.right(82.4);
    for v in [27.0, 32.0, 37.0, 42.0] {
        window(s, east, v, 1.3, [32.0, 33.6], [3, 2]);
        window(s, east, v, 1.3, [36.4, 38.0], [3, 2]);
    }
    for (f, places) in [
        (SITE.behind(46.8), [-61.0, -67.0, -73.0]),
        (SITE.left(56.8), [-41.0, -43.5, -45.7]),
    ] {
        for u in places {
            let half = if u > -50.0 { 0.9 } else { 1.3 };
            window(s, f, u, half, [32.4, 34.0], [3, 2]);
            window(s, f, u, half, [36.4, 38.0], [3, 2]);
        }
    }
    for &([u, v], y) in MACHINES {
        things::cooler(s, SITE.at(u, v), y + 0.1, SITE.0.v);
    }
    // The two large machines with six fans on the gym's building.
    for [u, v] in [[3.2, 60.5], [39.3, 60.6]] {
        SITE.cuboid(
            s,
            M(Mat::PaintGrey),
            [u - 1.5, u + 1.5],
            [36.0, 37.5],
            [v - 1.1, v + 1.1],
        );
        for i in 0..6 {
            let at = SITE.at(u - 1.0 + (i % 3) as f32, v - 0.5 + (i / 3) as f32);
            drum(s, DARK, at.into(), (37.5, 0.4), (37.58, 0.38), 14, 0.0);
        }
    }
}

fn high_street(s: &mut Scene) {
    let f = SITE.facing(-0.3);
    for u in FRONT_PAIRS {
        for side in [-0.95, 0.95] {
            window(s, f, u + side, 0.68, [32.2, 33.85], [2, 2]);
        }
    }
    window(s, f, 21.6, 0.4, [32.2, 33.85], [1, 2]);
    window(s, f, 23.5, 0.55, [32.2, 33.85], [2, 2]);
    for u in front_piers() {
        pier(s, f, u, if u > 60.0 { 31.1 } else { 31.4 }, 36.0);
    }
    for u in [34.5, 49.35, 59.1] {
        lamp(s, f.moved(0.0, 0.0, 0.11), u, 34.7);
    }
    soldiers(s, f, [20.21, 69.69], 34.95, 0.24);
    // The western porch.
    let f = SITE.facing(PORCH);
    for u in WEST_OPENINGS {
        stone(s, f, u, HALF, [HIGH_FLOOR, WEST_TOP], 0.27, false);
    }
    for u in WEST_PIERS {
        pier(s, f, u, HIGH_FLOOR + 0.1, 36.1);
    }
    for u in [4.92, 9.3] {
        lamp(s, f.moved(0.0, 0.0, 0.11), u, 34.4);
    }
    coping(s, f, [0.2, GABLE_U[0]], 36.1);
    let (west, half) = SITE.between([0.2, 2.4], [0.2, PORCH]);
    coping(s, west, [-half, half], 36.1);
    let f = SITE.facing(GABLE);
    spandrels(s, f, &ARCH, THICK);
    band(s, STONE, f, &ARCH.head(-0.012), &ARCH.head(0.42), [-0.06, 0.1]);
    for x in [
        [ARCH.u - ARCH.half - 0.42, ARCH.u - ARCH.half + 0.012],
        [ARCH.u + ARCH.half - 0.012, ARCH.u + ARCH.half + 0.42],
    ] {
        slab(s, STONE, f, x, [HIGH_FLOOR - 0.3, ARCH.spring], [-0.06, 0.1]);
    }
    let (middle, half) = ((GABLE_U[0] + GABLE_U[1]) / 2.0, (GABLE_U[1] - GABLE_U[0]) / 2.0);
    gable(s, f, middle, half, [36.1, 38.5], 0.5);
    for u in GABLE_PIERS {
        pier(s, f, u, HIGH_FLOOR + 0.1, 36.3);
    }
    cross(s, C(0x8b9096), f.p(ARCH.u, 36.75, 0.05), f.out, 1.05);
    // The name follows the arch, each letter turned a little further.
    let name = "ST. JOSEPH'S SCHOOL";
    let count = name.len() as f32;
    for (i, c) in name.chars().enumerate() {
        let turn = PI * (0.86 - 0.72 * (i as f32 + 0.5) / count);
        let up = f.right * turn.cos() + Vec3::Y * turn.sin();
        let right = f.right * turn.sin() - Vec3::Y * turn.cos();
        s.letters_along(
            Mat::Charcoal,
            &c.to_string(),
            f.p(ARCH.u, ARCH.spring, 0.03) + up * 2.25,
            (right, up),
            f.out,
            0.045,
        );
    }
    // At the back of the porch: the doors under the arch, and a dark window beside them.
    let back = SITE.facing(2.4);
    glass_doors(s, back, ARCH.u, HIGH_FLOOR, 34.5);
    // Pots with small firs on both sides of the arch.
    for u in POTS {
        let at = SITE.at(u, GABLE - 0.55);
        lathe(
            s,
            C(0x77736a),
            at.into(),
            &[(31.2, 0.2), (31.75, 0.3), (31.8, 0.33), (31.86, 0.33)],
            12,
            0.0,
        );
        s.mat(Mat::DarkLeaf).cone(Vec3::new(at.x, 31.84, at.y), 0.3, 1.0);
    }
}

/// The pale band along the top of a wall.
fn coping(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32) {
    slab(
        s,
        STONE,
        f,
        [a - 0.06, b + 0.06],
        [top - 0.22, top + 0.12],
        [-THICK - 0.06, 0.08],
    );
}

fn eastern_porch(s: &mut Scene) {
    let f = SITE.facing(EAST);
    for u in EAST_OPENINGS {
        stone(s, f, u, HALF, [LOW_FLOOR, EAST_TOP], 0.27, false);
    }
    for u in EAST_PIERS {
        pier(s, f, u, LOW_FLOOR + 0.1, 35.75);
    }
    for u in [74.3, 79.05] {
        lamp(s, f.moved(0.0, 0.0, 0.11), u, 34.1);
    }
    coping(s, f, [69.7, 84.1], 35.7);
    let (side, half) = SITE.between([84.1, EAST], [84.1, 0.0]);
    coping(s, side, [-half, half], 35.7);
    let east = SITE.right(84.1);
    stone(
        s,
        east,
        (SIDE[0] + SIDE[1]) / 2.0,
        (SIDE[1] - SIDE[0]) / 2.0,
        [LOW_FLOOR, EAST_TOP],
        0.27,
        false,
    );
    let rail = |s: &mut Scene, f: Face, [a, b]: [f32; 2]| {
        for y in [LOW_FLOOR + 0.1, LOW_FLOOR + 1.0] {
            slab(s, M(Mat::Metal), f, [a, b], [y, y + 0.05], [-0.17, -0.12]);
        }
        let count = ((b - a) / 0.13) as usize;
        for i in 1..count {
            let u = a + (b - a) * i as f32 / count as f32;
            slab(
                s,
                M(Mat::Metal),
                f,
                [u - 0.01, u + 0.01],
                [LOW_FLOOR + 0.12, LOW_FLOOR + 1.0],
                [-0.155, -0.135],
            );
        }
    };
    for u in &EAST_OPENINGS[1..] {
        rail(s, f, [u - HALF, u + HALF]);
    }
    rail(s, east, SIDE);
    let back = SITE.facing(0.0);
    glass_doors(s, back, EAST_OPENINGS[0], LOW_FLOOR, 33.7);
    for u in [76.7, 81.2] {
        slab(s, PANES, back, [u - 1.5, u + 1.5], [33.2, 33.75], [-0.02, 0.03]);
    }
}

fn round_the_yard(s: &mut Scene) {
    // The southern side: pairs of windows, and a door under a gable.
    let f = SITE.behind(18.3);
    for u in YARD_PAIRS {
        for side in [-0.95, 0.95] {
            window(s, f, -u + side, 0.68, [32.3, 33.85], [2, 2]);
        }
    }
    for u in [16.9, 53.6] {
        window(s, f, -u, 0.68, [32.3, 33.85], [2, 2]);
    }
    for u in yard_piers() {
        pier(s, f, -u, 31.55, 36.0);
    }
    SITE.cuboid(
        s,
        BRICK,
        [YARD_DOOR - 2.1, YARD_DOOR + 2.1],
        [31.0, 36.1],
        [18.2, 18.55],
    );
    let front = SITE.behind(18.55);
    gable(s, front, -YARD_DOOR, 2.1, [36.1, 37.8], 0.4);
    stone(s, front, -YARD_DOOR, 1.25, [31.5, 34.15], 0.28, false);
    glass_doors(s, front, -YARD_DOOR, 31.5, 34.15);
    cross(s, C(0xe6e4da), front.p(-YARD_DOOR, 36.15, 0.05), front.out, 0.8);
    // The door of the small part in the corner.
    let f = SITE.behind(CORNER[3]);
    slab(s, FRAME, f, [-60.4, -59.3], [31.45, 33.6], [-0.02, 0.03]);
    slab(s, PANES, f, [-60.32, -59.38], [31.7, 33.52], [-0.02, 0.04]);
    // The western wing, with its door under a ribbed roof.
    let west = SITE.right(13.6);
    for v in [22.6, 25.0, 33.0, 36.2] {
        window(
            s,
            west,
            v,
            if v > 30.0 { 1.2 } else { 0.7 },
            [32.3, 33.9],
            [if v > 30.0 { 3 } else { 2 }, 2],
        );
    }
    slab(s, FRAME, west, [28.0, 29.1], [31.5, 33.65], [-0.02, 0.03]);
    slab(s, PANES, west, [28.08, 29.02], [31.75, 33.57], [-0.02, 0.04]);
    // The strip of windows on its western side, towards the lane, and a few at its lower end.
    let lane = SITE.left(WEST_WALL);
    for i in 0..9 {
        window(s, lane, -(7.0 + 2.4 * i as f32), 1.05, [33.9, 35.3], [3, 1]);
    }
    for v in [33.5, 37.0, 40.2] {
        window(s, lane, -v, 0.6, [33.2, 34.3], [2, 1]);
    }
    let north = SITE.behind(42.3);
    for u in [2.4, 5.6] {
        window(s, north, -u, 0.65, [33.0, 34.3], [2, 2]);
    }
    slab(s, C(0x54606b), north, [-9.6, -8.6], [31.4, 33.5], [-0.02, 0.04]);
    // The two storeys east of the yard.
    for (f, places) in [(SITE.left(53.5), [-35.4, -35.4]), (SITE.behind(38.6), [-55.1, -55.1])] {
        for (u, y) in places.into_iter().zip([32.2, 36.3]) {
            window(s, f, u, 1.35, [y, y + 1.65], [3, 2]);
        }
    }
    let link = SITE.left(61.3);
    for v in [23.5, 28.5] {
        window(s, link, -v, 0.7, [32.3, 33.85], [2, 2]);
    }
}

fn gym_fronts(s: &mut Scene) {
    // Towards the yard: two bays with a blind panel, and the piers and the name between them.
    for (u, half, v) in [(4.1, 4.1, 52.8), (37.65, 4.35, 52.7)] {
        let f = SITE.facing(v);
        crown(s, f, u, half, [36.5, 37.7], 0.5);
        stone(s, f, u, 1.5, [31.3, 34.6], 0.28, false);
        for i in 0..20 {
            let y = 31.4 + 0.16 * i as f32;
            slab(s, C(0x9c563c), f, [u - 1.5, u + 1.5], [y, y + 0.03], [-0.01, 0.012]);
        }
        for x in [u - half + 0.42, u + half - 0.42] {
            pier(s, f, x, 31.4, 36.5);
        }
    }
    let f = SITE.facing(53.2);
    for u in [13.15, 28.95] {
        pier(s, f, u, FLOOR + 0.1, 36.55);
        lamp(s, f.moved(0.0, 0.0, 0.11), u, 34.7);
    }
    let f = SITE.facing(52.6);
    slab(s, STONE, f, [17.99, 24.31], [36.0, 37.75], [-0.32, 0.07]);
    for (text, y) in [("MONSIGNOR", 37.2), ("JOHN CUDDY HALL", 36.65)] {
        s.letters(Mat::Charcoal, text, f.p(21.15, y, 0.09), f.right, f.out, 0.045);
    }
    // Towards Washington Avenue: the name, four lamps, and the crowns over the tall windows.
    let f = SITE.behind(85.85);
    slab(s, STONE, f, [-25.75, -17.95], [39.7, 39.88], [-0.8, 0.05]);
    for (text, y) in [("ST JOSEPH'S", 37.9), ("CATHOLIC SCHOOL", 37.35)] {
        s.letters(Mat::Roof, text, f.p(-21.85, y, 0.03), f.right, f.out, 0.05);
    }
    let f = SITE.behind(85.4);
    for u in [9.3, 15.2, 28.2, 34.6] {
        lamp(s, f, -u, 34.6);
    }
    for (f, u, half) in [
        (SITE.behind(88.1), -4.3, 1.95),
        (SITE.left(-7.0), -82.6, 2.4),
        (SITE.behind(87.3), -39.8, 2.6),
        (SITE.right(47.1), 83.2, 2.6),
    ] {
        let top = if f.p(0.0, 0.0, 0.0).x > SITE.p3(20.0, 0.0, 80.0).x {
            36.15
        } else {
            35.45
        };
        // The bay stands forward of its wall, in two flat piers and what is over the window.
        for x in [[u - half, u - 1.45], [u + 1.45, u + half]] {
            slab(s, BRICK, f, x, [27.5, top], [0.0, 0.2]);
        }
        slab(s, BRICK, f, [u - 1.45, u + 1.45], [34.2, top], [0.0, 0.2]);
        slab(s, BRICK, f, [u - 1.45, u + 1.45], [27.5, 29.45], [0.0, 0.2]);
        crown(s, f.moved(0.0, 0.0, 0.2), u, half, [top, top + 1.15], 0.6);
    }
    // The flat roof over the western door.
    let f = SITE.left(-7.0);
    slab(s, STEEL, f, [-77.9, -75.5], [31.9, 32.05], [0.0, 1.3]);
    for u in [-77.7, -75.7] {
        bar(
            s,
            STEEL,
            SITE.facing(-u),
            [-7.0, 32.9],
            [-8.25, 32.05],
            0.05,
            [-0.025, 0.025],
        );
    }
}
