//! The steps, the concrete paths, the lawn behind, the needles under the pines, a few shrubs and the cooling units.

use super::*;
use outdoors::{handrail, shrub, steps};

/// The path that goes round the front from the side door to the car park, and the short one to the owners' porch.
fn path() -> [Vec<Vec2>; 2] {
    let line = |points: &[[f32; 2]]| points.iter().map(|&p| p.into()).collect();
    [
        line(&[
            [-8709.4, 1488.75],
            [-8707.0, 1488.6],
            [-8705.4, 1489.05],
            [-8704.0, 1489.9],
            [-8701.9, 1492.25],
            [-8701.0, 1495.0],
            [-8700.95, 1513.6],
            [-8701.3, 1515.9],
            [-8702.5, 1517.5],
            [-8705.0, 1519.0],
            [-8709.0, 1521.5],
            [-8711.75, 1523.5],
            [-8713.75, 1527.0],
            [-8714.2, 1529.6],
        ]),
        line(&[[-8714.4, 1518.5], [-8711.9, 1523.3]]),
    ]
}

/// The surveyed ground every five metres from here: rows along x, one row for each z. The map's own heights are averages
/// over ten metres, and lose the low mound that the house was set on.
const CORNER: Vec2 = Vec2::new(-8745.0, 1480.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 15]; 15] = [
    [37.27, 37.39, 37.55, 37.75, 37.85, 37.96, 38.18, 38.43, 38.79, 38.92, 39.05, 39.34, 39.71, 40.05, 40.46],
    [37.06, 37.37, 37.41, 37.82, 37.84, 37.94, 38.22, 38.97, 38.96, 38.96, 39.20, 39.45, 39.88, 40.29, 40.59],
    [37.29, 37.35, 37.71, 37.91, 38.35, 38.13, 39.11, 39.17, 39.20, 39.16, 39.29, 39.55, 39.95, 40.29, 40.64],
    [38.03, 38.07, 38.13, 38.33, 38.63, 39.17, 39.23, 39.27, 39.30, 39.29, 39.50, 39.78, 40.10, 40.43, 40.90],
    [38.67, 38.29, 38.34, 38.54, 38.79, 39.48, 39.63, 39.52, 39.54, 39.38, 39.60, 39.82, 40.21, 40.49, 40.70],
    [38.57, 38.26, 38.44, 38.59, 38.89, 39.72, 39.77, 39.68, 39.31, 39.35, 39.60, 39.85, 40.12, 40.32, 40.60],
    [37.86, 38.06, 38.46, 38.67, 39.08, 39.83, 39.89, 39.66, 39.34, 39.30, 39.63, 39.82, 40.00, 40.16, 40.40],
    [37.54, 37.85, 38.17, 38.77, 39.10, 39.85, 39.74, 39.50, 39.44, 39.32, 39.64, 39.76, 39.91, 39.99, 40.29],
    [37.18, 37.38, 37.71, 38.51, 39.07, 39.70, 39.63, 39.36, 39.26, 39.26, 39.41, 39.51, 39.72, 39.88, 40.37],
    [37.06, 37.23, 37.43, 37.91, 39.06, 39.35, 39.34, 39.32, 38.98, 39.11, 39.23, 39.32, 39.40, 39.67, 40.22],
    [37.07, 37.18, 37.41, 37.78, 39.05, 39.16, 39.25, 39.33, 39.22, 38.71, 39.09, 39.29, 39.67, 39.83, 40.14],
    [37.18, 37.31, 37.53, 38.37, 38.97, 39.11, 39.20, 39.30, 39.29, 38.58, 38.89, 39.06, 39.26, 39.52, 40.19],
    [37.46, 37.62, 37.80, 38.81, 38.98, 39.10, 39.19, 39.28, 39.04, 38.53, 38.77, 39.08, 39.27, 39.52, 40.42],
    [37.98, 38.01, 38.27, 38.88, 38.99, 39.11, 39.21, 39.28, 38.58, 38.54, 38.85, 39.18, 39.37, 39.69, 40.57],
    [38.35, 38.48, 38.84, 38.98, 39.09, 39.16, 39.18, 39.21, 38.68, 38.85, 39.10, 39.41, 39.60, 39.86, 40.80],
];

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

const WIDE: f32 = 1.28;

/// The plans of all paving out of doors that is not a floor.
fn paving() -> Vec<Vec<[f32; 2]>> {
    let mut plans = Vec::new();
    for line in path() {
        for w in line.windows(2) {
            plans.push(Model::band(w[0], w[1], WIDE));
        }
        for p in &line[1..line.len() - 1] {
            plans.push(outdoors::round(*p, WIDE / 2.0, 12));
        }
    }
    plans.push(outdoors::round(Vec2::new(-8701.5, 1515.6), 2.1, 24));
    // To the tenants' steps, and before the side door.
    plans.push(outdoors::rect([-8702.6, 1497.6, -8701.4, 1499.8]));
    plans.push(outdoors::rect([-8710.4, 1488.2, -8708.7, 1489.4]));
    plans
}

fn car_park() -> Vec<[f32; 2]> {
    vec![
        [-8727.0, 1529.4],
        [-8712.0, 1529.0],
        [-8708.4, 1535.0],
        [-8710.5, 1547.5],
        [-8721.5, 1549.5],
        [-8727.6, 1541.0],
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // Bare earth with needles before the house and at its sides, and grass behind.
    s.lay(
        tile,
        Mat::Mulch,
        &[
            [-8716.0, 1485.0],
            [-8683.0, 1485.0],
            [-8683.0, 1528.5],
            [-8706.0, 1528.5],
            [-8716.0, 1520.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-8738.0, 1496.0],
            [-8716.0, 1494.0],
            [-8716.0, 1527.0],
            [-8733.0, 1524.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-8708.6, 1490.4],
            [-8704.8, 1491.2],
            [-8702.4, 1494.6],
            [-8702.4, 1497.2],
            [-8708.6, 1495.6],
        ],
        2,
    );
    s.lay(tile, Mat::Asphalt, &car_park(), 2);
    for plan in paving() {
        s.lay(tile, Mat::Concrete, &plan, 3);
    }
}

/// The two cooling units behind the kitchen: `[u0, v0, u1, v1]`.
const UNITS: [[f32; 4]; 2] = [[20.0, 11.0, 20.85, 11.85], [21.6, 11.0, 22.45, 11.85]];

fn shrubs() -> impl Iterator<Item = (Vec2, f32, Mat)> {
    let row = (0..5).map(|i| {
        (
            SITE.at(19.9 + 0.85 * i as f32, 4.75),
            0.42 + 0.06 * (i % 3) as f32,
            Mat::DarkLeaf,
        )
    });
    row.chain([
        (SITE.at(19.45, 0.55), 0.5, Mat::DarkLeaf),
        (SITE.at(19.45, 1.45), 0.48, Mat::DarkLeaf),
        (SITE.at(19.45, 2.3), 0.46, Mat::FreshLeaf),
    ])
}

/// The steps to the tenants' porch: their middle, and half their width.
const STEPS: f32 = 16.35;

pub fn build(m: &mut Model) {
    let foot = SITE.at(STEPS, -0.65);
    steps(
        m,
        foot,
        SITE.at(STEPS, 0.22),
        2.25,
        [map::ground(foot), FLOOR - 0.03],
        Mat::RedBrick,
    );
    // The landing and the steps at the side door, with a rail on each side.
    let landing = SITE.plan([23.68, 5.84, 24.95, 7.44]);
    m.floor(landing.clone(), FLOOR - 0.03, 0.1, Mat::RedPaver, Mat::RedBrick);
    m.show(Mat::RedBrick, wound(landing), FOOT, FLOOR - 0.13);
    let (head, foot) = (SITE.at(24.95, 6.64), SITE.at(26.0, 6.64));
    let low = map::ground(foot);
    steps(m, foot, head, 1.6, [low, FLOOR - 0.03], Mat::RedBrick);
    for v in [5.88, 7.4] {
        handrail(
            m,
            SITE.at(26.0, v),
            SITE.at(24.95, v),
            [low, FLOOR - 0.03],
            Mat::Charcoal,
        );
        m.solid(
            Mat::Charcoal,
            SITE.plan([23.8, v - 0.025, 24.95, v + 0.025]),
            FLOOR + 0.84,
            FLOOR + 0.89,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (p, size, leaf) in shrubs() {
        shrub(s, p, size, leaf);
    }
    for [u0, v0, u1, v1] in UNITS {
        let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
        SITE.cuboid(
            s,
            M(Mat::Concrete),
            [u0 - 0.08, u1 + 0.08],
            [y - 0.3, y + 0.06],
            [v0 - 0.08, v1 + 0.08],
        );
        SITE.cuboid(s, C(0x3f4345), [u0, u1], [y + 0.06, y + 0.86], [v0, v1]);
        let p = SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0).to_array();
        drum(s, C(0x232628), p, (y + 0.86, 0.34), (y + 0.88, 0.34), 16, 0.0);
        for i in 0..7 {
            let h = y + 0.14 + 0.1 * i as f32;
            SITE.cuboid(
                s,
                C(0x5b6062),
                [u0 - 0.008, u1 + 0.008],
                [h, h + 0.02],
                [v0 - 0.008, v1 + 0.008],
            );
        }
    }
}
