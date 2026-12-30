//! The porch and steps of the house, the garden with its walls, and the car park.

use std::sync::LazyLock;

use super::{blocks::WHITE, *};

/// Garden walls: from, to.
const WALLS: [[[f32; 2]; 2]; 2] = [[[88.6, 15.4], [102.4, 15.4]], [[102.4, 8.0], [102.4, 15.55]]];
const PORCH: [f32; 4] = [98.5, 21.7, 100.8, 31.4];
const SOUTH_PORCH: [f32; 4] = [86.7, 30.9, 91.7, 33.7];
/// The floor of the porches.
const DECK: f32 = 37.85;
/// The raised walk along the south wing.
const DOCK: [f32; 4] = [56.4, 26.1, 76.0, 27.6];
const BENCHES: [[f32; 2]; 3] = [[96.6, 0.2], [97.5, -8.0], [93.0, -13.5]];

fn columns() -> impl Iterator<Item = [f32; 2]> {
    let front = [21.95, 23.8, 26.4, 28.8, 31.15].map(|v| [100.55, v]);
    let south = [86.95, 89.0].map(|u| [u, 33.45]);
    front.into_iter().chain(south)
}

fn wall_plans() -> impl Iterator<Item = [f32; 4]> {
    WALLS
        .into_iter()
        .map(|[a, b]| [a[0] - 0.15, a[1] - 0.15, b[0] + 0.15, b[1] + 0.15])
}

/// The front porch and its steps, which a player can walk on.
pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(FRAME.rect(PORCH), DECK, 0.08, Mat::Putty, Mat::Trim);
    m.solid(Mat::RedBrick, FRAME.rect(PORCH), 35.2, DECK - 0.1);
    let (foot, head) = (FRAME.at(102.7, 25.1), FRAME.at(100.8, 25.1));
    outdoors::steps(&mut m, foot, head, 2.3, [map::ground(foot) - 0.03, DECK], Mat::RedBrick);
    // Brick beside the steps.
    for v in [23.7, 26.25] {
        m.solid(
            Mat::RedBrick,
            FRAME.rect([100.82, v, 102.3, v + 0.25]),
            35.2,
            DECK - 0.35,
        );
    }
    m
});

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The drive along the south wing, and the row by the west wing.
    s.lay(
        tile,
        Mat::Asphalt,
        &FRAME.outline(&[
            [-10.0, 27.4],
            [78.0, 26.0],
            [78.0, 32.5],
            [70.0, 36.4],
            [22.0, 35.6],
            [-10.0, 31.0],
        ]),
        1,
    );
    s.lay(tile, Mat::Asphalt, &FRAME.rect([-10.0, -2.0, -2.2, 27.5]), 1);
    for i in 0..11 {
        let v = -0.6 + i as f32 * 2.65;
        s.lay_path(tile, Mat::WhitePaint, &[FRAME.at(-9.8, v), FRAME.at(-4.9, v)], 0.1, 3);
    }
    for u in (0..6)
        .map(|i| 22.6 + i as f32 * 3.7)
        .chain((0..5).map(|i| 58.4 + i as f32 * 3.7))
    {
        s.lay_path(
            tile,
            Mat::WhitePaint,
            &[FRAME.at(u, 32.0), FRAME.at(u + 3.4, 27.7)],
            0.1,
            3,
        );
    }
    s.lay(tile, Mat::Navy, &FRAME.rect([60.6, 30.4, 61.8, 31.6]), 3);
    // Paths in the garden, and the walk to the steps of the house.
    let path = |s: &mut Scene, line: &[[f32; 2]], wide: f32, mat: Mat| {
        let line: Vec<Vec2> = line.iter().map(|&[u, v]| FRAME.at(u, v)).collect();
        s.lay_path(tile, mat, &line, wide, 2);
    };
    path(
        s,
        &[
            [86.8, 15.0],
            [87.4, 11.5],
            [89.0, 7.5],
            [89.3, 3.0],
            [89.4, -4.0],
            [90.2, -8.6],
            [88.6, -11.6],
            [85.8, -12.0],
        ],
        1.4,
        Mat::Concrete,
    );
    path(
        s,
        &[[89.0, 7.5], [91.5, 7.2], [96.0, 7.4], [99.0, 8.4]],
        1.3,
        Mat::Concrete,
    );
    path(s, &[[89.4, -4.0], [93.0, -3.0], [97.5, -3.4]], 1.3, Mat::Concrete);
    path(s, &[[90.2, -8.6], [94.0, -11.0], [97.0, -11.4]], 1.3, Mat::Concrete);
    s.lay(tile, Mat::RedPaver, &FRAME.rect([95.2, -5.6, 99.6, 0.8]), 3);
    path(s, &[[102.5, 25.1], [111.0, 25.1]], 2.1, Mat::RedPaver);
}

pub fn draw(s: &mut Scene) {
    for plan in wall_plans() {
        let y = map::ground(FRAME.at((plan[0] + plan[2]) / 2.0, (plan[1] + plan[3]) / 2.0));
        boxed(s, C(0x9a5b45), plan, [y - 1.2, y + 1.25]);
        boxed(
            s,
            C(0xb9afa0),
            [plan[0] - 0.05, plan[1] - 0.05, plan[2] + 0.05, plan[3] + 0.05],
            [y + 1.25, y + 1.35],
        );
    }
    for [u, v] in BENCHES {
        outdoors::bench(s, FRAME.at(u, v), -FRAME.u, Mat::Bark);
    }
    // The porches: a floor on brick, white columns and a beam over them.
    boxed(s, C(0x9a5b45), SOUTH_PORCH, [35.2, DECK]);
    for [u, v] in columns() {
        lathe(
            s,
            WHITE,
            FRAME.at(u, v).into(),
            &[
                (DECK, 0.2),
                (DECK + 0.2, 0.2),
                (DECK + 0.21, 0.15),
                (41.2, 0.12),
                (41.21, 0.2),
                (41.35, 0.2),
            ],
            10,
            0.0,
        );
    }
    boxed(s, WHITE, [100.35, 21.75, 100.75, 31.35], [41.35, 41.68]);
    boxed(s, WHITE, [86.75, 33.25, 91.7, 33.65], [41.35, 41.68]);
    // Rails between the columns, but for the way in.
    for [a, b] in [[21.95, 23.8], [26.4, 28.8], [28.8, 31.15]] {
        boxed(s, WHITE, [100.5, a + 0.15, 100.6, b - 0.15], [DECK + 0.85, DECK + 0.93]);
        let count = ((b - a - 0.3) / 0.22) as usize;
        for i in 0..=count {
            let v = a + 0.2 + i as f32 * 0.22;
            boxed(s, WHITE, [100.53, v - 0.02, 100.57, v + 0.02], [DECK, DECK + 0.85]);
        }
    }
    for v in [PORCH[1] + 0.1, PORCH[3] - 0.1] {
        boxed(s, WHITE, [98.6, v - 0.05, 100.4, v + 0.05], [DECK + 0.85, DECK + 0.93]);
        for i in 0..8 {
            let u = 98.75 + i as f32 * 0.22;
            boxed(s, WHITE, [u - 0.02, v - 0.02, u + 0.02, v + 0.02], [DECK, DECK + 0.85]);
        }
    }
    // The front door, with glass beside it.
    let f = Face::new(at(98.5, 25.1, DECK), way(1.0, 0.0));
    slab(s, WHITE, f, [-1.3, 1.3], [0.0, 3.0], [0.0, 0.12]);
    slab(s, C(0x5a3426), f, [-0.5, 0.5], [0.05, 2.2], [0.12, 0.15]);
    for side in [-0.88f32, 0.88] {
        panel(s, M(Mat::LitWindow), f, [side - 0.25, side + 0.25], [0.5, 2.2], 0.13);
    }
    panel(s, M(Mat::LitWindow), f, [-1.1, 1.1], [2.35, 2.8], 0.13);
    // The raised walk on the south, with a door to it.
    boxed(s, M(Mat::Concrete), DOCK, [35.2, 40.0]);
    let [u0, _, u1, v1] = DOCK;
    boxed(s, M(Mat::Steel), [u0, v1 - 0.1, u1, v1 - 0.04], [40.95, 41.0]);
    for i in 0..=13 {
        let u = u0 + 0.03 + i as f32 * (u1 - u0 - 0.06) / 13.0;
        boxed(
            s,
            M(Mat::Steel),
            [u - 0.03, v1 - 0.1, u + 0.03, v1 - 0.04],
            [40.0, 40.95],
        );
    }
    // The way in from the garden, under the porch's gable, and one from the car park.
    for (place, out) in [
        (at(88.2, -2.7, 39.8), way(1.0, 0.0)),
        (at(-2.2, 6.0, 38.4), way(-1.0, 0.0)),
    ] {
        let f = Face::new(place, out);
        slab(s, WHITE, f, [-1.7, 1.7], [0.0, 2.6], [0.0, 0.1]);
        for u in [-1.05f32, 0.0, 1.05] {
            panel(s, M(Mat::LitWindow), f, [u - 0.48, u + 0.48], [0.1, 2.45], 0.11);
        }
    }
}
