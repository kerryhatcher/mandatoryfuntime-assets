//! The point of land round the house: the wall along Georgia Avenue, the picket fence on it, the yard, the plants at the front
//! and the tall cedar at the corner.

use super::*;
use crate::city::world::outdoors::{fence, shrub};

/// The wall along Georgia Avenue stands on a line `v = START + RISE * u`.
const START: f32 = 7.9;
const RISE: f32 = 0.465;
/// Where the land ends in the east, and where the wall ends at the neighbour's.
const TIP: f32 = -17.0;
const WEST: f32 = 16.2;
/// Where the fence along Jefferson Terrace stands.
const STREET: f32 = -2.35;
/// The cedar's foot.
const CEDAR: Vec2 = Vec2::new(16.4, 0.6);
const HOLD: Ink = C(0x864a37);
const FENCE: Mat = Mat::Sage;

fn hold(u: f32) -> f32 {
    START + RISE * u
}

/// The middle line of the wall: the ground above it is on its north side.
fn wall_line() -> Vec<Vec2> {
    let count = 14;
    (0..=count)
        .map(|i| TIP + (WEST - TIP) * i as f32 / count as f32)
        .map(|u| SITE.at(u, hold(u)))
        .collect()
}

/// How high the ground is behind the wall. It steps down at the house.
fn behind(u: f32) -> f32 {
    if u < -0.5 { 34.72 } else { 34.32 }
}

fn fences() -> [Vec<Vec2>; 3] {
    let at = |u: f32, v: f32| SITE.at(u, v);
    let hold_line = [TIP, WEST].map(|u| at(u, hold(u) - 0.3));
    [
        vec![at(3.4, FORE - 0.06), at(3.4, STREET), at(TIP, STREET), hold_line[0]],
        hold_line.to_vec(),
        vec![at(RIGHT + 0.06, -0.1), at(RIGHT + 0.9, -0.1)],
    ]
}

/// The low plants under the kitchen's window, and how big each is.
fn low_plants() -> [(Vec2, f32); 9] {
    std::array::from_fn(|i| (SITE.at(7.4 + i as f32 * 0.7, -0.42), 0.3 + 0.08 * (i % 3) as f32))
}

fn yard() -> Vec<[f32; 2]> {
    SITE.outline(&[
        [TIP, STREET],
        [3.4, STREET],
        [3.4, FORE],
        [RIGHT, 0.0],
        [WEST, 0.0],
        [WEST, hold(WEST)],
        [TIP, hold(TIP)],
    ])
}

/// The brick sidewalk below the wall.
fn sidewalk() -> Vec<[f32; 2]> {
    SITE.outline(&[
        [TIP, hold(TIP) + 0.2],
        [WEST, hold(WEST) + 0.2],
        [WEST, hold(WEST) + 1.5],
        [TIP, hold(TIP) + 1.5],
    ])
}

fn bed() -> Vec<[f32; 2]> {
    SITE.plan([7.0, -0.95, 13.6, 0.0])
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &yard(), 1);
    s.lay(tile, Mat::Mulch, &SITE.plan([-13.5, -1.6, -5.5, 0.8]), 2);
    s.lay(tile, Mat::RedPaver, &sidewalk(), 1);
    s.lay(tile, Mat::Mulch, &bed(), 2);
}

pub fn draw(s: &mut Scene) {
    // The wall, with a thicker foot and bare mortar where it has been washed out.
    for w in wall_line().windows(2) {
        let middle = (w[0] + w[1]) / 2.0;
        let u = (middle - SITE.at(0.0, 0.0)).dot(SITE.0.u);
        let along = (w[1] - w[0]).normalize();
        let along = Vec3::new(along.x, 0.0, along.y);
        let top = behind(u) + 0.06;
        let foot = map::ground(SITE.at(u, hold(u) + 0.8)).min(32.6) - 0.6;
        block(
            s,
            HOLD,
            Vec3::new(middle.x, (top + foot) / 2.0, middle.y),
            along,
            Vec3::new(w[0].distance(w[1]), top - foot, 0.36),
        );
        block(
            s,
            DARK_BRICK,
            Vec3::new(middle.x, top + 0.035, middle.y),
            along,
            Vec3::new(w[0].distance(w[1]), 0.07, 0.42),
        );
    }
    // Its face: lines of brick, and patches where the lime shows.
    let f = SITE.between([WEST, hold(WEST) + 0.2], [TIP, hold(TIP) + 0.2]).0;
    let half = SITE.at(WEST, hold(WEST)).distance(SITE.at(TIP, hold(TIP))) / 2.0;
    let place = |x: f32| WEST + (TIP - WEST) * (x + half) / (2.0 * half);
    for i in 0..60 {
        let t = (i as f32 * 0.618_034).fract();
        let x = -half + 0.7 + (2.0 * half - 1.6) * t;
        let (wide, tall) = (0.25 + 0.45 * (i as f32 * 0.37).fract(), 0.07 + 0.075 * (i % 3) as f32);
        let y = 32.75 + (behind(place(x)) - 33.0) * (i as f32 * 0.271).fract();
        let paint = [C(0xa9907f), C(0x9a6f5c), C(0x6f3b2d)][i % 3];
        slab(
            s,
            paint,
            f,
            [x - wide, x + wide],
            [y, y + tall],
            [-0.01, 0.004 + 0.002 * (i % 3) as f32],
        );
        slab(
            s,
            paint,
            f,
            [x - wide * 0.6, x + wide * 0.7],
            [y + tall, y + tall + 0.075],
            [-0.01, 0.004 + 0.002 * (i % 3) as f32],
        );
    }
    for i in 0..9 {
        let y = 32.15 + 0.225 * i as f32;
        slab(s, C(0x74402f), f, [-half, half], [y, y + 0.014], [-0.01, 0.003]);
    }
    let [yard, hold_line, gate] = fences();
    fence(s, &yard, 1.15, (0.14, 0.07), FENCE);
    // On the wall it stands level, whatever the ground's grid does there.
    let f = SITE.between([WEST, hold(WEST) - 0.12], [TIP, hold(TIP) - 0.12]).0;
    let half = hold_line[0].distance(hold_line[1]) / 2.0;
    let count = (half * 2.0 / 0.14) as usize;
    for i in 0..=count {
        // Its own `u` runs from the west end to the east.
        let x = -half + 2.0 * half * i as f32 / count as f32;
        let base = behind(WEST + (TIP - WEST) * i as f32 / count as f32) + 0.1;
        if i % 17 == 0 {
            slab(
                s,
                M(FENCE),
                f,
                [x - 0.055, x + 0.055],
                [base - 0.05, base + 1.32],
                [-0.06, 0.05],
            );
        } else {
            slab(s, M(FENCE), f, [x - 0.035, x + 0.035], [base, base + 1.15], [0.0, 0.02]);
        }
    }
    let step = -half + 2.0 * half * (WEST + 0.5) / (WEST - TIP);
    for (a, b, base) in [(-half, step, behind(5.0) + 0.1), (step, half, behind(-5.0) + 0.1)] {
        for y in [0.2, 0.9] {
            slab(s, M(FENCE), f, [a, b], [base + y, base + y + 0.07], [-0.035, 0.0]);
        }
    }
    fence(s, &gate, 1.5, (0.11, 0.016), Mat::Metal);

    // The cedar: a bare thin top over a dense skirt.
    let p = SITE.at(CEDAR.x, CEDAR.y);
    let base = map::ground(p);
    lathe(
        s,
        M(Mat::Bark),
        p.into(),
        &[(base - 0.2, 0.24), (base + 4.0, 0.17), (base + 13.6, 0.03)],
        8,
        0.0,
    );
    for (y, r, tall) in [
        (2.3, 1.75, 3.8),
        (3.6, 1.7, 3.8),
        (5.2, 1.45, 3.8),
        (7.0, 1.15, 3.4),
        (8.8, 0.8, 3.0),
        (10.6, 0.5, 3.2),
    ] {
        s.mat(Mat::DarkLeaf).cone(Vec3::new(p.x, base + y, p.y), r, tall);
    }
    for (i, (p, r)) in low_plants().into_iter().enumerate() {
        shrub(s, p, r, if i % 2 == 0 { Mat::DarkLeaf } else { Mat::FreshLeaf });
    }
    // A few shrubs in the yard.
    for [u, v, r] in [
        [-5.6, -1.5, 0.5],
        [-7.4, -1.6, 0.45],
        [-10.5, -1.5, 0.55],
        [-4.9, 1.3, 0.5],
        [-4.8, 3.2, 0.45],
        [-1.6, 5.0, 0.4],
    ] {
        shrub(s, SITE.at(u, v), r, Mat::DarkLeaf);
    }
}
