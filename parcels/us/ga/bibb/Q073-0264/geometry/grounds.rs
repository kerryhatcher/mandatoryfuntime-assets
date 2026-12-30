//! The stone steps, the brick paving before them, beds and shrubs, the name board and the white post.

use glam::IVec2;

use super::*;
use crate::city::world::house::iron_rail;

/// The steps, from their foot to the door, and the walls of rough stone beside them, whose smooth white tops slope with the steps.
const STEPS: [f32; 2] = [-1.8, -0.1];
const CHEEKS: [[f32; 4]; 2] = [
    [MIDDLE - 1.9, -1.8, MIDDLE - 1.42, 0.0],
    [MIDDLE + 1.42, -1.8, MIDDLE + 1.9, 0.0],
];
const PAVING: &[[f32; 2]] = &[
    [6.6, -1.8],
    [10.6, -1.8],
    [11.4, -6.7],
    [6.3, -7.3],
    [5.6, -5.6],
    [5.8, -3.4],
];
/// The round bed at the corner, and the one along the front.
const CHEEK_TOPS: [f32; 2] = [35.72, 36.55];
const BED: ([f32; 2], f32) = ([3.9, -5.5], 1.45);
const BORDERS: [[f32; 4]; 2] = [[2.6, -1.9, 6.6, 0.0], [10.6, -1.5, 14.8, 0.0]];
/// Clipped round shrubs, and the roses.
const ROUND: [([f32; 2], f32); 7] = [
    ([3.15, -1.0], 0.62),
    ([4.2, -1.0], 0.66),
    ([5.25, -1.0], 0.6),
    ([6.1, -0.95], 0.42),
    ([11.1, -0.75], 0.38),
    ([12.3, -1.5], 0.42),
    ([13.4, -1.55], 0.42),
];
const ROSES: [[f32; 2]; 3] = [[3.15, -5.45], [3.65, -6.1], [4.55, -5.55]];
/// Low clipped shrubs round the edge of the round bed.
const SMALL: [[f32; 2]; 8] = [
    [2.75, -5.1],
    [2.8, -6.1],
    [3.4, -6.7],
    [4.3, -6.7],
    [4.95, -6.2],
    [5.1, -5.4],
    [4.7, -4.6],
    [3.7, -4.35],
];
/// The name board stands among the roses and looks to the corner of the streets.
const BOARD: [f32; 2] = [3.95, -5.2];
const LOOK: [f32; 2] = [-0.55, -0.835];
const POST: [f32; 2] = [5.75, -1.95];

fn round() -> Vec<[f32; 2]> {
    circle(BED.0[0], BED.0[1], BED.1, 0.0, std::f32::consts::TAU * 15.0 / 16.0, 15)
}

fn ground(at: [f32; 2]) -> f32 {
    map::ground(SITE.at(at[0], at[1]))
}

pub fn build(m: &mut Model) {
    let (foot, head) = (SITE.at(MIDDLE, STEPS[0]), SITE.at(MIDDLE, STEPS[1]));
    steps(m, foot, head, 2.86, [map::ground(foot), FLOOR], Mat::Stone);
    for part in CHEEKS {
        m.solid(Mat::Stone, SITE.plan(part), 34.2, CHEEK_TOPS[0] - 0.1);
    }
}

pub fn draw(s: &mut Scene) {
    for (at, size) in ROUND {
        outdoors::shrub(s, SITE.at(at[0], at[1]), size, Mat::DarkLeaf);
    }
    for at in SMALL {
        outdoors::shrub(s, SITE.at(at[0], at[1]), 0.17, Mat::DarkLeaf);
    }
    // The walls beside the steps: rough stone, and a smooth slab along the slope.
    for [u0, v0, u1, v1] in CHEEKS {
        let f = SITE.right(u1);
        let [low, high] = CHEEK_TOPS;
        prism(
            s,
            M(Mat::Stone),
            f,
            &[[v0, low - 0.1], [v1, low - 0.1], [v1, high - 0.12]],
            [u0 - u1, 0.0],
        );
        prism(
            s,
            WHITE,
            f,
            &[[v0 - 0.05, low - 0.12], [v1, high - 0.12], [v1, high], [v0 - 0.05, low]],
            [u0 - u1 - 0.04, 0.04],
        );
    }
    for (i, at) in ROSES.into_iter().enumerate() {
        outdoors::shrub(s, SITE.at(at[0], at[1]), 0.42, Mat::FreshLeaf);
        let y = ground(at);
        for k in 0..5 {
            let a = (i * 5 + k) as f32 * 2.4;
            let p = SITE.at(at[0] + 0.3 * a.cos(), at[1] + 0.3 * a.sin());
            lathe(
                s,
                C([0xd0603a, 0xe0a04a][k % 2]),
                [p.x, p.y],
                &[(y + 0.62, 0.015), (y + 0.68, 0.06), (y + 0.73, 0.02)],
                6,
                0.0,
            );
        }
    }
    for u in [MIDDLE - 1.25, MIDDLE + 1.25] {
        iron_rail(
            s,
            &SITE,
            &[[u, ground([u, STEPS[0]]) + 0.1, STEPS[0]], [u, FLOOR, STEPS[1]]],
        );
    }
    // The name board on its black stand, with a scroll on top.
    let y = ground(BOARD);
    let f = Face::new(SITE.p3(BOARD[0], 0.0, BOARD[1]), SITE.turned(LOOK.into()));
    let u = 0.0;
    for side in [-0.6, 0.6] {
        slab(
            s,
            IRON,
            f,
            [u + side - 0.02, u + side + 0.02],
            [y - 0.3, y + 1.22],
            [-0.02, 0.02],
        );
    }
    slab(s, WHITE, f, [u - 0.56, u + 0.56], [y + 0.4, y + 1.05], [-0.02, 0.02]);
    slab(s, IRON, f, [u - 0.6, u + 0.6], [y + 1.08, y + 1.11], [-0.015, 0.015]);
    for side in [-0.2, 0.2] {
        ring(s, IRON, f, [u + side, y + 1.21], 0.075, 0.1, [-0.012, 0.012]);
    }
    s.letters(
        Mat::Charcoal,
        "HIGH STREET",
        f.p(u, y + 0.82, 0.026),
        f.right,
        f.out,
        0.0125,
    );
    s.letters(Mat::Charcoal, "CHURCH", f.p(u, y + 0.62, 0.026), f.right, f.out, 0.0125);
    // The slim white post.
    let y = ground(POST);
    SITE.cuboid(
        s,
        WHITE,
        [POST[0] - 0.05, POST[0] + 0.05],
        [y - 0.3, y + 2.5],
        [POST[1] - 0.05, POST[1] + 0.05],
    );
}

pub fn lay(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &SITE.outline(PAVING), 1);
    s.lay(tile, Mat::Mulch, &SITE.outline(&round()), 1);
    for part in BORDERS {
        s.lay(tile, Mat::Mulch, &SITE.plan(part), 2);
    }
}
