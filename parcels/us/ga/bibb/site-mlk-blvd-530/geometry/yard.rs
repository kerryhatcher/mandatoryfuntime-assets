//! The nook behind number 530: a fire bowl on gravel with four orange chairs, raised beds, and steps to the court.

use super::*;
use crate::city::world::outdoors::{round, steps};

const PATIO: f32 = -4.75;
const COURT: f32 = -5.4;
const NOOK: [f32; 4] = [0.5, 17.0, 8.1, 27.0];
const BOWL: [f32; 2] = [3.9, 20.3];
/// Beds with low stone walls along the building's north side and the Lofts.
const BEDS: [[f32; 4]; 2] = [[6.9, 18.6, 8.1, 27.0], [0.5, 23.2, 1.7, 27.0]];
const STEPS: [f32; 2] = [2.1, 5.9];

pub fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Paver, &SITE.plan(NOOK), 2);
    s.lay(tile, Mat::Putty, &round(SITE.at(BOWL[0], BOWL[1]), 1.9, 20), 3);
    s.lay(tile, Mat::Concrete, &SITE.plan([-0.2, -1.9, LONG + 0.2, -0.02]), 2);
    s.lay(tile, Mat::Concrete, &SITE.plan([LONG + 0.05, 0.0, LONG + 1.1, DEEP]), 2);
}

fn low_wall(r: [f32; 4]) -> [[f32; 4]; 4] {
    let [a, b, c, d] = r;
    [
        [a, b, c, b + 0.25],
        [a, d - 0.25, c, d],
        [a, b + 0.25, a + 0.25, d - 0.25],
        [c - 0.25, b + 0.25, c, d - 0.25],
    ]
}

pub fn build(m: &mut Model) {
    // A level floor over the fall of the ground, held by a stone wall on the side of the court.
    m.floor(SITE.plan([0.5, 16.95, 8.15, 27.0]), PATIO, 1.0, Mat::Paver, Mat::Stone);
    steps(
        m,
        SITE.at(4.0, 28.2),
        SITE.at(4.0, 27.0),
        STEPS[1] - STEPS[0],
        [COURT, PATIO],
        Mat::Stone,
    );
    for r in BEDS {
        for w in low_wall(r) {
            firm(m, Mat::Stone, w, [PATIO - 0.6, PATIO + 0.45]);
        }
        let [a, b, c, d] = r;
        firm(
            m,
            Mat::Mulch,
            [a + 0.25, b + 0.25, c - 0.25, d - 0.25],
            [PATIO - 0.6, PATIO + 0.38],
        );
    }
    for [a, b] in [[0.5, STEPS[0]], [STEPS[1], 8.1]] {
        firm(m, Mat::Stone, [a, 27.0, b, 27.3], [COURT - 0.6, PATIO + 0.45]);
    }
    let c = SITE.at(BOWL[0], BOWL[1]);
    m.show(Mat::Putty, round(c, 1.9, 20), PATIO - 0.05, PATIO + 0.014);
    m.solid(Mat::Stone, round(c, 0.5, 14), PATIO, PATIO + 0.4);
    m.show(Mat::Charcoal, round(c, 0.4, 14), PATIO + 0.3, PATIO + 0.415);
    for i in 0..4 {
        let way = Vec2::from_angle((0.5 + i as f32) * std::f32::consts::FRAC_PI_2);
        let at = c + way * 1.35;
        m.solid(
            Mat::Orange,
            turned(at, -way, [-0.3, -0.3, 0.3, 0.3]),
            PATIO + 0.28,
            PATIO + 0.33,
        );
        m.solid(
            Mat::Orange,
            turned(at, -way, [-0.38, -0.27, -0.3, 0.27]),
            PATIO + 0.3,
            PATIO + 0.95,
        );
        for b in [[-0.4, -0.3], [0.3, 0.4]] {
            m.solid(
                Mat::Orange,
                turned(at, -way, [-0.32, b[0], 0.38, b[1]]),
                PATIO + 0.5,
                PATIO + 0.54,
            );
            m.show(
                Mat::Orange,
                turned(at, -way, [0.24, b[0] + 0.02, 0.31, b[1] - 0.02]),
                PATIO,
                PATIO + 0.5,
            );
            m.show(
                Mat::Orange,
                turned(at, -way, [-0.32, b[0] + 0.02, -0.25, b[1] - 0.02]),
                PATIO,
                PATIO + 0.5,
            );
        }
    }
    m.light(SITE.at(4.0, 18.0), PATIO + 3.0, 30_000.0, 8.0);
}

pub fn draw(s: &mut Scene) {
    outdoors::fence(
        s,
        &[SITE.at(0.42, 17.0), SITE.at(0.42, 27.2)],
        1.2,
        (0.14, 0.018),
        Mat::Metal,
    );
    for [a, b, c, d] in BEDS {
        for i in 0..6 {
            let v = b + 0.6 + (d - b - 1.2) * i as f32 / 5.0;
            let at = SITE.at((a + c) / 2.0, v);
            let size = 0.3 + 0.05 * (i % 3) as f32;
            s.mat(if i % 2 == 0 { Mat::FreshLeaf } else { Mat::DarkLeaf })
                .tuft(Vec3::new(at.x, PATIO + 0.35 + size * 0.5, at.y), Vec3::splat(size));
        }
    }
    // The guitar of rusted plates that stands on the pavement before number 548, on its steel foot.
    let at = SITE.at(35.6, -2.6);
    let y = map::ground(at);
    let f = Face::new(Vec3::new(at.x, y, at.y), Vec3::new(-SITE.0.v.x, 0.0, -SITE.0.v.y));
    let rust = [C(0x6b3f2a), C(0x54301f), C(0x7d4c30)];
    slab(s, M(Mat::Steel), f, [-0.55, 0.55], [-0.2, 0.25], [-0.3, 0.3]);
    for (i, (half, a, b)) in [
        (0.5, 0.25, 0.55),
        (0.56, 0.55, 0.85),
        (0.44, 0.85, 1.05),
        (0.38, 1.05, 1.25),
        (0.43, 1.25, 1.5),
        (0.3, 1.5, 1.62),
    ]
    .into_iter()
    .enumerate()
    {
        slab(s, rust[i % 3], f, [-half, half], [a, b], [-0.16, 0.16]);
    }
    for i in 0..5 {
        let y = 1.62 + 0.34 * i as f32;
        let shift = 0.05 * (i % 2) as f32;
        slab(
            s,
            C(0x26262a),
            f,
            [-0.1 + shift, 0.12 + shift],
            [y, y + 0.33],
            [-0.1, 0.1],
        );
    }
}
