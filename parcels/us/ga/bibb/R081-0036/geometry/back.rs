//! Behind the hall: a passage with restrooms and offices, and the back door over the car park. No photo shows any of
//! it, so all of it is a guess but for the outer walls and the steps.

use super::*;
use crate::city::world::outdoors::steps;

const WALL: Mat = Mat::Putty;
const HEAD: f32 = -1.5;

/// The deck at the back door and the steps to the car park.
const DECK: [f32; 4] = [8.4, 58.9, 10.3, 61.1];
const GROUND: f32 = -6.2;

pub fn build(m: &mut Model) {
    let y = [FLOOR, HEAD];
    m.floor(
        SITE.plan([IN[0] - 0.1, hall::END, IN[1] + 0.1, MID + 0.1]),
        FLOOR,
        0.3,
        Mat::PaintGrey,
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([10.4, MID + 0.1, 20.0, EAST - 0.1]),
        FLOOR,
        0.3,
        Mat::PaintGrey,
        Mat::Concrete,
    );
    show(
        m,
        Mat::Trim,
        [IN[0] - 0.1, hall::END + 0.05, IN[1] + 0.2, MID],
        [HEAD, HEAD + 0.08],
    );
    show(m, Mat::Trim, [10.4, MID, 20.0, EAST - 0.1], [HEAD, HEAD + 0.08]);
    // Outer walls of the low part at the back, and the south side.
    wall(m, Mat::RedBrick, [[20.5, TALL], [20.5, MID]], 0.2, [FOOT, 1.45], &[]);
    wall(
        m,
        Mat::RedBrick,
        [[10.45, MID], [10.45, EAST]],
        0.3,
        [FOOT, -0.95],
        &[[7.7, 8.8, FLOOR - 0.06, FLOOR + 2.18]],
    );
    wall(m, Mat::RedBrick, [[19.95, MID], [19.95, EAST]], 0.3, [FOOT, -0.95], &[]);
    wall(
        m,
        Mat::RedBrick,
        [[10.6, EAST - 0.15], [19.8, EAST - 0.15]],
        0.3,
        [FOOT, -0.95],
        &[
            [3.0, 4.2, FLOOR + 1.0, FLOOR + 2.2],
            [6.0, 7.2, FLOOR + 1.0, FLOOR + 2.2],
        ],
    );
    for u in [13.6, 16.6] {
        firm(
            m,
            Mat::ClearGlass,
            [u, EAST - 0.16, u + 1.2, EAST - 0.14],
            [FLOOR + 1.0, FLOOR + 2.2],
        );
    }
    wall(
        m,
        WALL,
        [[10.6, MID], [20.3, MID]],
        0.16,
        y,
        &[[0.9, 2.1, FLOOR, FLOOR + 2.15]],
    );
    // The deck and the steps down to the cars.
    m.floor(SITE.plan(DECK), FLOOR, 2.0, Mat::Concrete, Mat::Concrete);
    steps(
        m,
        SITE.at(4.9, 60.0),
        SITE.at(DECK[0], 60.0),
        2.1,
        [GROUND, FLOOR],
        Mat::Concrete,
    );
    m.light(SITE.at(9.0, 60.0), -2.0, 24_000.0, 7.0);
}

/// The rails of the deck and the steps.
fn rails() -> [[[f32; 3]; 2]; 3] {
    let [a, near, _, far] = DECK;
    [
        [[4.9, near + 0.05, GROUND], [a, near + 0.05, FLOOR]],
        [[4.9, far - 0.05, GROUND], [a, far - 0.05, FLOOR]],
        [[a, far - 0.05, FLOOR], [10.3, far - 0.05, FLOOR]],
    ]
}

pub fn draw(s: &mut Scene) {
    let [a, near, b, _] = DECK;
    for [p, q] in rails()
        .into_iter()
        .chain([[[a, near + 0.05, FLOOR], [b, near + 0.05, FLOOR]]])
    {
        let (p, q) = (SITE.p3(p[0], p[2], p[1]), SITE.p3(q[0], q[2], q[1]));
        for h in [0.5, 0.95] {
            crate::city::world::poplar_parks::beam(s, Mat::Metal, p + Vec3::Y * h, q + Vec3::Y * h, 0.045);
        }
        for t in [0.02, 0.5, 0.98] {
            let c = p.lerp(q, t);
            s.mat(Mat::Metal)
                .block(c + Vec3::Y * 0.4, Vec3::X, Vec3::new(0.045, 1.1, 0.045));
        }
    }
    SITE.cuboid(s, C(0xd9d5ca), [10.33, 20.07], [-1.1, -0.93], [MID, EAST - 0.03]);
}
