//! What shows from the street: the joints of the stones, the stepped frames, the sign, the roof with the drum, and the grounds.

use glam::IVec2;

use super::*;
use crate::city::world::outdoors::{shrub, up};

/// The parts of a line that no gap covers.
pub fn spans([a, b]: [f32; 2], gaps: impl Iterator<Item = [f32; 2]>) -> Vec<[f32; 2]> {
    let mut left = vec![[a, b]];
    for [p, q] in gaps {
        left = left
            .into_iter()
            .flat_map(|[a, b]| [[a, b.min(p)], [a.max(q), b]])
            .filter(|s| s[1] - s[0] > 0.02)
            .collect();
    }
    left
}

/// The face of a wall from its left end, looking to `out`.
fn face(from: Vec2, out: Vec2) -> Face {
    Face::new(Vec3::new(from.x, 0.0, from.y), Vec3::new(out.x, 0.0, out.y))
}

/// The dark lines between the large stones of a wall, but not within `holes`: from and to, and their heights.
fn joints(s: &mut Scene, f: Face, long: f32, shift: f32, holes: &[([f32; 2], [f32; 2])]) {
    const COURSE: f32 = 0.625;
    let high = TOP - 0.12;
    for k in 0..16 {
        let y = 0.4 + (k + 1) as f32 * COURSE;
        if y < high - 0.1 {
            for u in spans(
                [0.0, long],
                holes.iter().filter(|h| y > h.1[0] && y < h.1[1]).map(|h| h.0),
            ) {
                slab(s, JOINT, f, u, [y - 0.008, y + 0.008], [-0.01, 0.003]);
            }
        }
        let mut u = 0.55 + (k % 3) as f32 * 0.43 - shift.rem_euclid(1.3);
        while u < long - 0.1 {
            let [low, top] = [y - COURSE + 0.008, (y - 0.008).min(high)];
            if u > 0.1 {
                for v in spans(
                    [low, top],
                    holes.iter().filter(|h| u > h.0[0] && u < h.0[1]).map(|h| h.1),
                ) {
                    slab(s, JOINT, f, [u - 0.007, u + 0.007], v, [-0.01, 0.003]);
                }
            }
            u += 1.3;
        }
    }
}

/// The raised frame of stone round a small window: a wide one with a narrow step within, and ears at the sill.
fn frame(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    for (near, far, out) in [(0.02, 0.24, 0.05), (0.24, 0.52, 0.1)] {
        for way in [-1.0, 1.0] {
            let [a, b] = [u + way * (half + near), u + way * (half + far)];
            slab(
                s,
                FRAME,
                f,
                [a.min(b), a.max(b)],
                [low - near, high + near],
                [-0.01, out],
            );
        }
        slab(
            s,
            FRAME,
            f,
            [u - half - far, u + half + far],
            [high + near, high + far],
            [-0.01, out],
        );
    }
    slab(
        s,
        FRAME,
        f,
        [u - half - 0.66, u + half + 0.66],
        [low - 0.26, low - 0.02],
        [-0.01, 0.15],
    );
}

/// A tall entrance: a frame that steps in four times, the sides and the ceiling of what lies behind it, and the glass at its back.
fn portal(s: &mut Scene, f: Face, long: f32, mirror: bool) {
    let at = |u: f32| if mirror { long - u } else { u };
    let middle = at(DOOR);
    const STEP: f32 = 0.5;
    let gap = |k: f32| Gap::new(middle, HALF + STEP * (3.0 - k), [FOOT, 7.15 + 0.63 * (3.0 - k)], 0.0);
    brickwork(s, STONE, f, [0.007, long - 0.007], [FOOT, TOP], 0.4, &[gap(0.0)]);
    for k in 0..3 {
        let (outer, inner) = (gap(k as f32), gap(k as f32 + 1.0));
        let d = -0.16 * (k + 1) as f32;
        for way in [-1.0, 1.0] {
            let [a, b] = [middle + way * inner.half, middle + way * (outer.half + 0.02)];
            slab(
                s,
                FRAME,
                f,
                [a.min(b), a.max(b)],
                [FOOT, outer.spring + 0.02],
                [d - 0.3, d],
            );
        }
        slab(
            s,
            FRAME,
            f,
            [middle - inner.half - 0.01, middle + inner.half + 0.01],
            [inner.spring, outer.spring + 0.015],
            [d - 0.3, d - 0.002],
        );
    }
    for way in [-1.0, 1.0] {
        let [a, b] = [middle + way * (HALF - 0.004), middle + way * (HALF + 0.3)];
        slab(s, STONE, f, [a.min(b), a.max(b)], [FOOT, 7.3], [0.01 - DEEP, -0.6]);
    }
    slab(
        s,
        FRAME,
        f,
        [middle - HALF - 0.1, middle + HALF + 0.1],
        [7.144, 7.4],
        [0.01 - DEEP, -0.6],
    );
    // Bars across the glass, and a band of green panels before the upper floor.
    let g = f.moved(0.0, 0.0, -DEEP);
    for (u, half) in [(-1.9, 0.9), (0.0, 0.92), (1.9, 0.9)] {
        for k in 0..10 {
            let y = FLOOR + 0.62 * (k + 1) as f32;
            if u == 0.0 && !mirror && y < FLOOR + 2.6 {
                continue;
            }
            slab(
                s,
                GREEN,
                g,
                [middle + u - half + 0.01, middle + u + half - 0.01],
                [y - 0.03, y + 0.03],
                [-0.12, -0.05],
            );
        }
        slab(
            s,
            C(0x3f8f7e),
            g,
            [middle + u - half + 0.012, middle + u + half - 0.012],
            [CEILING - 0.06, UPPER + 0.04],
            [-0.11, -0.06],
        );
    }
}

/// One of the three seals: a dark round plate with a rim, and a simple shape of ours in it.
fn seal(s: &mut Scene, f: Face, u: f32, y: f32, kind: usize) {
    let (dark, gold) = (C(0x23262c), C(0x9c8357));
    ring(s, gold, f, [u, y], 0.32, 0.37, [-0.01, 0.05]);
    disc(s, dark, f, [u, y], 0.33, 0.035);
    ring(s, gold, f, [u, y], 0.2, 0.215, [0.0, 0.042]);
    if kind == 0 {
        slab(s, gold, f, [u - 0.12, u + 0.12], [y - 0.05, y], [0.0, 0.043]);
        disc(s, gold, f, [u - 0.06, y + 0.07], 0.05, 0.043);
    } else {
        for k in -1..=1 {
            slab(
                s,
                gold,
                f,
                [u + k as f32 * 0.07 - 0.015, u + k as f32 * 0.07 + 0.015],
                [y - 0.09, y + 0.05],
                [0.0, 0.043],
            );
        }
        slab(s, gold, f, [u - 0.12, u + 0.12], [y - 0.12, y - 0.09], [0.0, 0.043]);
        slab(s, gold, f, [u - 0.11, u + 0.11], [y + 0.05, y + 0.08], [0.0, 0.043]);
    }
}

/// The walls outside, as one line.
pub fn outline() -> Vec<[f32; 2]> {
    let mut all: Vec<[f32; 2]> = [NW, NE, EAST].map(Into::into).to_vec();
    all.extend((0..=FACETS).rev().map(|i| -> [f32; 2] { tower(i, ROUND).into() }));
    all.extend([SOUTH, SW].map(<[f32; 2]>::from));
    all
}

/// The floors of the two entrances, outside the glass.
pub fn recesses() -> [Vec<[f32; 2]>; 2] {
    [(SOUTH, SOUTH_WAY, SOUTH_OUT), (EAST, EAST_WAY, EAST_OUT)].map(|(from, way, out)| {
        wound(
            [(-HALF, 0.02), (HALF, 0.02), (HALF, -DEEP - 0.03), (-HALF, -DEEP - 0.03)]
                .map(|(u, d)| on(from, way, out, DOOR + u, d).into())
                .to_vec(),
        )
    })
}

/// The flagpoles, from the building to the corner, each with its height.
const POLES: [([f32; 2], f32); 4] = [
    ([353.1, 843.0], 8.6),
    ([354.05, 843.8], 8.6),
    ([354.9, 844.75], 8.6),
    ([355.8, 845.6], 8.6),
];
const LAMPS: [[f32; 2]; 2] = [[332.95, 846.75], [351.4, 846.75]];
/// The wall of large rough blocks at the north, that holds the higher ground of the neighbour.
const BLOCKS: [[f32; 2]; 2] = [[351.9, 816.2], [358.4, 816.9]];
const BLOCKS_HIGH: f32 = 3.3;
/// The clipped shrub before the entrance on the boulevard, and the roses beside the walk.
const SHRUB: [f32; 2] = [355.4, 834.3];
const ROSES: [[f32; 2]; 4] = [[343.8, 843.2], [345.3, 845.6], [347.6, 844.6], [349.4, 845.9]];

const BRICK_WALK: [[f32; 2]; 10] = [
    [339.0, 838.4],
    [338.5, 840.3],
    [337.75, 843.2],
    [337.2, 845.5],
    [335.5, 847.2],
    [343.4, 847.2],
    [342.4, 845.2],
    [342.1, 843.2],
    [342.9, 841.1],
    [346.0, 839.8],
];
const BED: [[f32; 2]; 8] = [
    [343.1, 841.2],
    [342.3, 843.2],
    [342.6, 845.2],
    [343.6, 847.2],
    [347.6, 847.4],
    [350.0, 845.6],
    [349.6, 841.6],
    [346.2, 840.0],
];
const LAWN: [[f32; 2]; 4] = [[323.0, 814.9], [357.9, 814.9], [357.9, 847.8], [323.0, 847.8]];
const WALK: [f32; 4] = [326.0, 847.7, 357.9, 849.45];
const TO_POLES: [[f32; 2]; 7] = [
    [353.2, 843.1],
    [355.9, 844.9],
    [357.9, 844.9],
    [357.9, 847.75],
    [354.9, 847.75],
    [355.0, 845.7],
    [353.2, 843.7],
];
/// The sign of the bay for disabled people.
const SIGN: [f32; 2] = [331.1, 846.3];
const GRATE: [f32; 4] = [330.1, 838.2, 333.6, 839.2];

pub fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LAWN.to_vec()), 2);
    s.lay(tile, Mat::Concrete, &rect(WALK), 3);
    s.lay(tile, Mat::Concrete, &wound(TO_POLES.to_vec()), 4);
    s.lay(tile, Mat::Mulch, &wound(BED.to_vec()), 3);
    s.lay(tile, Mat::RedPaver, &wound(BRICK_WALK.to_vec()), 4);
    s.lay(tile, Mat::Concrete, &rect([335.0, 847.1, 343.8, 847.75]), 3);
    // Pale stones along both edges of the brick.
    for edge in [&BRICK_WALK[..5], &BRICK_WALK[5..]] {
        s.lay_path(
            tile,
            Mat::Concrete,
            &edge.iter().map(|&p| p.into()).collect::<Vec<Vec2>>(),
            0.42,
            5,
        );
    }
}

pub fn draw(s: &mut Scene) {
    // The stones of the walls. Each run that has an outer side is one of the first ones.
    for (i, run) in RUNS.iter().take(4 + FACETS).enumerate() {
        let f = run.front();
        let mut holes: Vec<_> = run
            .holes
            .iter()
            .map(|h| ([h.at[0] - 0.53, h.at[1] + 0.53], [h.y[0] - 0.27, h.y[1] + 0.53]))
            .collect();
        if i == 2 {
            // Behind the words and the seals the joints would run through the letters.
            holes.push(([0.2, 4.6], [3.6, 6.4]));
        }
        joints(
            s,
            f,
            run.length(),
            if i < 4 { 0.0 } else { i as f32 * run.length() },
            &holes,
        );
        if i < 4 {
            for h in &run.holes {
                frame(s, f, (h.at[0] + h.at[1]) / 2.0, WINDOW, h.y);
            }
        }
        slab(
            s,
            COPING,
            f,
            [-0.02, run.length() + 0.02],
            [TOP - 0.002, TOP + 0.07],
            [-0.44, 0.05],
        );
    }
    // The windows of the tower: one frame round the wide one, and one round each small one.
    let tower_face = |i: usize| RUNS[4 + i].front();
    let wide = RUNS[4].length();
    for i in 3..=5 {
        slab(s, FRAME, tower_face(i), [0.0, wide], [5.87, 6.2], [-0.01, 0.1]);
        slab(
            s,
            FRAME,
            tower_face(i),
            [-0.01, wide + 0.01],
            [3.62, 3.93],
            [-0.01, 0.15],
        );
    }
    slab(s, FRAME, tower_face(2), [wide - 0.34, wide], [3.62, 6.2], [-0.01, 0.1]);
    slab(s, FRAME, tower_face(6), [0.0, 0.34], [3.62, 6.2], [-0.01, 0.1]);
    for (i, [low, high]) in [(1, [1.7, 2.6]), (11, [6.2, 7.35]), (12, [7.15, 8.5])] {
        let f = tower_face(i);
        for y in [[low - 0.3, low - 0.02], [high + 0.02, high + 0.28]] {
            slab(s, FRAME, f, [-0.12, wide + 0.12], y, [-0.01, 0.12]);
        }
        for u in [[-0.12, 0.04], [wide - 0.04, wide + 0.12]] {
            slab(s, FRAME, f, u, [low - 0.02, high + 0.02], [-0.01, 0.1]);
        }
    }
    let south = face(SOUTH, SOUTH_OUT);
    let far = on(EAST, EAST_WAY, EAST_OUT, EAST_LONG, 0.0);
    portal(s, south, SOUTH_LONG, false);
    portal(s, face(far, EAST_OUT), EAST_LONG, true);
    for (f, long) in [(south, SOUTH_LONG), (face(far, EAST_OUT), EAST_LONG)] {
        slab(
            s,
            COPING,
            f,
            [-0.02, long + 0.02],
            [TOP - 0.004, TOP + 0.066],
            [-0.44, 0.05],
        );
    }
    // The sign beside the entrance on the boulevard, seen from there: the seals, one word in blue, and three lines.
    let f = RUNS[2].front();
    for (u, y, kind) in [(1.65, 5.35, 0), (2.4, 5.75, 1), (3.15, 5.3, 2)] {
        seal(s, f, u, y, kind);
    }
    roof(s);
    grounds(s);
}

fn roof(s: &mut Scene) {
    let dark = C(0x3a3b3e);
    // The drum over the operations room: ribbed metal, with a deck lower than its rim.
    for k in 0..12 {
        let (a, b) = (corner(k, 6.25), corner(k + 1, 6.25));
        let middle = (a + b) / 2.0;
        let out = (middle - HUB).normalize();
        let f = face(middle, out);
        let half = a.distance(b) / 2.0;
        slab(s, dark, f, [-half, half], [ROOF - 0.1, 12.9], [-0.2, 0.0]);
        slab(s, COPING, f, [-half - 0.03, half + 0.03], [12.9, 12.98], [-0.25, 0.05]);
        for i in 0..7 {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / 7.0;
            slab(s, C(0x505256), f, [u - 0.02, u + 0.02], [ROOF, 12.89], [-0.01, 0.03]);
        }
    }
    let deck: Vec<Vec3> = (0..12)
        .map(|k| {
            let p = corner(k, 6.2);
            Vec3::new(p.x, 10.5, p.y)
        })
        .collect();
    sheet3(s, C(0x5b5d5f), &deck, Vec3::Y * 900.0);
    for [x, z] in [[337.4, 828.9], [339.7, 830.0]] {
        cube(s, C(0xb9bcb8), [x - 1.0, x + 1.0], [10.62, 11.7], [z - 0.5, z + 0.5]);
        for u in [-0.5, 0.5] {
            drum(s, C(0x2b2d2f), [x + u, z], (11.7, 0.4), (11.74, 0.4), 14, 0.0);
        }
        for u in [-0.9, 0.82] {
            cube(s, C(0x77797a), [x + u, x + u + 0.08], [10.5, 10.62], [z - 0.5, z + 0.5]);
        }
    }
    // A box with a sloping top in the corner to the north-west, and a small machine near the tower.
    let f = face(vec2(332.5, 822.0), Vec2::X);
    prism(
        s,
        dark,
        f,
        &[[-2.1, ROOF], [2.1, ROOF], [2.1, 10.1], [-2.1, 12.4]],
        [-1.9, 0.0],
    );
    cube(s, C(0xb9bcb8), [349.3, 350.5], [ROOF, 10.2], [836.4, 837.5]);
}

fn grounds(s: &mut Scene) {
    let pale = C(0xc9ccca);
    for ([x, z], high) in POLES {
        let y = map::ground(vec2(x, z));
        lathe(
            s,
            C(0xb5b2aa),
            [x, z],
            &[(y - 0.1, 0.32), (y + 0.06, 0.32), (y + 0.07, 0.02)],
            12,
            0.0,
        );
        lathe(
            s,
            pale,
            [x, z],
            &[(y, 0.085), (y + high, 0.045), (y + high + 0.02, 0.01)],
            10,
            0.0,
        );
        lathe(
            s,
            C(0xb0924c),
            [x, z],
            &[
                (y + high, 0.01),
                (y + high + 0.05, 0.08),
                (y + high + 0.11, 0.09),
                (y + high + 0.19, 0.01),
            ],
            10,
            0.0,
        );
    }
    for [x, z] in LAMPS {
        let y = map::ground(vec2(x, z));
        let black = C(0x3a4654);
        lathe(
            s,
            black,
            [x, z],
            &[
                (y - 0.05, 0.2),
                (y + 0.08, 0.2),
                (y + 0.16, 0.12),
                (y + 0.5, 0.09),
                (y + 0.55, 0.05),
                (y + 2.9, 0.045),
                (y + 2.95, 0.1),
                (y + 3.08, 0.13),
            ],
            10,
            0.0,
        );
        lathe(
            s,
            M(Mat::LampWarm),
            [x, z],
            &[(y + 3.08, 0.12), (y + 3.25, 0.19), (y + 3.45, 0.17), (y + 3.52, 0.12)],
            12,
            0.0,
        );
        lathe(
            s,
            C(0xd8dad6),
            [x, z],
            &[(y + 3.52, 0.17), (y + 3.62, 0.09), (y + 3.7, 0.03), (y + 3.8, 0.01)],
            12,
            0.0,
        );
    }
    // The wall of blocks, each course a little back from the one below.
    let [a, b] = BLOCKS.map(Vec2::from);
    let long = a.distance(b);
    let way = (b - a) / long;
    let f = face((a + b) / 2.0, way.perp());
    let y = map::ground(b) - 0.3;
    let inks = [C(0x9b9384), C(0x8d8678), C(0xa59d8d)];
    slab(
        s,
        C(0x5f5a50),
        f,
        [-long / 2.0, long / 2.0],
        [y, y + BLOCKS_HIGH + 0.2],
        [-0.3, 0.2],
    );
    for k in 0..8 {
        let count = (long / 0.62) as usize;
        for i in 0..count {
            let w = long / count as f32;
            let u = -long / 2.0 + i as f32 * w + if k % 2 == 0 { 0.0 } else { w * 0.45 };
            let out = 0.26 - k as f32 * 0.006;
            slab(
                s,
                inks[(i * 5 + k * 3) % 3],
                f,
                [u + 0.015, (u + w - 0.015).min(long / 2.0)],
                [y + k as f32 * 0.43 + 0.01, y + (k + 1) as f32 * 0.43 - 0.01],
                [-0.25, out],
            );
        }
    }
    slab(
        s,
        C(0xb5ae9f),
        f,
        [long / 2.0 - 0.02, long / 2.0 + 0.4],
        [y, y + BLOCKS_HIGH + 0.35],
        [-0.33, 0.33],
    );
    // The low kerb with a grate at the foot of the south wall.
    let [x0, z0, x1, z1] = GRATE;
    let y = map::ground(vec2(x0, z1));
    cube(s, C(0xa49e92), [x0, x1], [y - 0.1, y + 0.2], [z0 - 0.2, z1]);
    cube(
        s,
        C(0x2e3032),
        [x0 + 0.12, x1 - 0.12],
        [y + 0.1, y + 0.23],
        [z0 - 0.15, z1 - 0.12],
    );
    shrub(s, SHRUB.into(), 2.4, Mat::DarkLeaf);
    for p in ROSES {
        shrub(s, p.into(), 0.8, Mat::FreshLeaf);
        for k in 0..5 {
            let a = k as f32 * 1.26;
            let at = up(
                vec2(p[0] + 0.28 * a.cos(), p[1] + 0.28 * a.sin()),
                0.62 + 0.04 * (k % 2) as f32,
            );
            block(s, M(Mat::Rose), at, Vec3::X, Vec3::splat(0.1));
        }
    }
    // The sign of the bay for disabled people.
    let p = Vec2::from(SIGN);
    let y = map::ground(p);
    cube(
        s,
        C(0x5c6468),
        [p.x - 0.025, p.x + 0.025],
        [y - 0.1, y + 1.5],
        [p.y - 0.025, p.y + 0.025],
    );
    let f = face(p, Vec2::Y);
    slab(s, C(0x2a62a8), f, [-0.16, 0.16], [y + 1.02, y + 1.5], [0.02, 0.04]);
    slab(s, C(0xf0f2f2), f, [-0.07, 0.07], [y + 1.2, y + 1.38], [0.03, 0.044]);
}
