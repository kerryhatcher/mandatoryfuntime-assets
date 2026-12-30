//! The four fronts on Fifth Street, and the dock before them.

use super::*;

/// The dock's pieces: from and to along the street, how far out, and how high.
const DOCKS: [([f32; 2], f32, f32); 4] = [
    ([356.7, 371.3], 537.0, -6.6),
    ([371.3, 386.3], 537.0, -6.0),
    ([397.4, 403.5], 536.8, -5.5),
    ([403.5, 417.2], 536.9, -5.3),
];
/// The parapet of the north front goes up in steps to the south: from and to, and the top.
const STEPS: [([f32; 2], f32); 3] = [
    ([356.7, 360.9], -1.35),
    ([360.9, 366.2], -0.85),
    ([366.2, 371.0], -0.35),
];
/// Where the frames of the old awning stand.
const FRAMES: [f32; 4] = [357.6, 362.2, 366.6, 370.4];
/// The roll-up door of the north front.
const DOOR: [f32; 2] = [358.6, 361.2];

pub fn build(m: &mut Model) {
    let inner = EAST - THICK;
    for ([a, b], top) in STEPS {
        firm(m, Mat::TanBrick, [inner, a, EAST, b], [FOOT, top]);
    }
    for (i, top) in [(1, 2.75), (2, 4.25), (3, 4.2)] {
        firm(
            m,
            Mat::RedBrick,
            [inner, LINES[i] + 0.2, EAST, LINES[i + 1] - 0.2],
            [FOOT, top],
        );
    }
    for ([a, b], out, y) in DOCKS {
        m.floor(rect([EAST, a, out, b]), y, 2.0, Mat::Concrete, Mat::Concrete);
    }
    // A step up from the low strip.
    m.floor(
        rect([EAST, 396.8, 536.0, 397.4]),
        -6.1,
        1.0,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The low strip of concrete before the third front.
    m.floor(
        rect([EAST, 386.3, 536.0, 396.8]),
        -6.7,
        1.0,
        Mat::Concrete,
        Mat::Concrete,
    );
}

pub fn draw(s: &mut Scene) {
    north(s);
    let f = east(EAST);
    for (i, top, dock) in [(1, 2.75, -6.0), (2, 4.25, -6.7), (3, 4.2, -5.3)] {
        brick(s, f, [-LINES[i + 1] + 0.2, -LINES[i] - 0.2], top, dock);
    }
    // Blue paint, worn, along the edge of the north dock.
    let edge = east(537.0);
    for (a, b) in [(356.8, 359.7), (360.4, 364.9), (365.3, 370.9)] {
        slab(s, C(0x6f8794), edge, [-b, -a], [-7.05, -6.65], [0.0, 0.015]);
    }
}

fn north(s: &mut Scene) {
    let f = east(EAST);
    for (i, ([a, b], top)) in STEPS.into_iter().enumerate() {
        // Purple paint above, plaster below, and pale bricks along the top.
        slab(s, C(0x5b3a4d), f, [-b, -a], [-2.75, top - 0.3], [0.0, 0.03]);
        slab(s, C(0xa9a08e), f, [-b, -a], [-6.6, -2.75], [0.0, 0.025]);
        slab(
            s,
            C(0xc2ab7e),
            f,
            [-b - 0.02 * i as f32, -a + 0.02 * i as f32],
            [top - 0.3, top + 0.04],
            [-THICK - 0.03, 0.07],
        );
    }
    let [a, b] = DOOR;
    slab(s, C(0x8c8576), f, [-b - 0.15, -a + 0.15], [-6.6, -3.1], [0.025, 0.05]);
    slab(s, C(0xd0c9b4), f, [-b, -a], [-6.58, -3.25], [0.05, 0.07]);
    for i in 1..11 {
        let y = -6.58 + 0.3 * i as f32;
        slab(s, C(0xa8a18e), f, [-b, -a], [y - 0.015, y + 0.015], [0.07, 0.085]);
    }
    // Old patches of red paint, on the door and beside it.
    slab(s, C(0x7a2a35), f, [-b + 0.5, -a - 0.4], [-5.6, -4.25], [0.085, 0.095]);
    slab(s, C(0x7a2a35), f, [-368.6, -367.4], [-5.5, -4.3], [0.025, 0.04]);
    // The posts of an awning that has gone.
    let rust = RUST;
    for z in FRAMES {
        let p = |x: f32, y: f32| Vec3::new(x, y, z);
        bar3(s, rust, p(536.0, -6.6), p(536.0, -3.35), 0.14);
        bar3(s, rust, p(EAST + 0.05, -3.3), p(536.0, -3.3), 0.1);
        bar3(s, rust, p(EAST + 0.05, -6.5), p(535.93, -3.6), 0.09);
    }
    bar3(
        s,
        rust,
        Vec3::new(536.0, -3.27, 357.5),
        Vec3::new(536.0, -3.27, 370.5),
        0.16,
    );
}

/// A brick front of five bays between piers, two rows of windows closed with block or boards, and a wide door.
fn brick(s: &mut Scene, f: Face, [from, to]: [f32; 2], top: f32, dock: f32) {
    let pier = M(Mat::RedBrick);
    let wide = (to - from) / 5.0;
    for i in 0..=5 {
        let u = from + wide * i as f32;
        slab(
            s,
            pier,
            f,
            [(u - 0.28).max(from), (u + 0.28).min(to)],
            [FOOT, top - 0.62],
            [0.0, 0.1],
        );
    }
    // Teeth of brick under the parapet, and stone along the top of it.
    slab(s, pier, f, [from, to], [top - 0.62, top - 0.45], [0.0, 0.14]);
    let count = ((to - from) / 0.42) as usize;
    for i in 0..count {
        let u = from + (to - from) * (i as f32 + 0.5) / count as f32;
        slab(s, pier, f, [u - 0.09, u + 0.09], [top - 0.45, top - 0.2], [0.0, 0.09]);
    }
    slab(s, pier, f, [from, to], [top - 0.2, top - 0.04], [0.0, 0.13]);
    slab(
        s,
        M(Mat::Concrete),
        f,
        [from, to],
        [top - 0.04, top + 0.05],
        [-THICK - 0.03, 0.18],
    );
    let upper = [top - 3.1, top - 1.3];
    let lower = [dock + 1.1, dock + 3.0];
    for i in 0..5 {
        let u = from + wide * (i as f32 + 0.5);
        if i == 2 {
            opening(s, f, u, 1.25, [dock, dock + 3.1], C(0x6e6a60));
            for x in [u - 0.63, u + 0.63] {
                slab(
                    s,
                    C(0x57534a),
                    f,
                    [x - 0.55, x + 0.55],
                    [dock + 0.15, dock + 2.8],
                    [0.03, 0.05],
                );
            }
        } else {
            opening(s, f, u, 0.62, lower, if i % 2 == 0 { C(0x8d8c88) } else { C(0x7d6c52) });
            slab(
                s,
                M(Mat::Concrete),
                f,
                [u - 0.75, u + 0.75],
                [lower[0] - 0.14, lower[0]],
                [0.0, 0.09],
            );
        }
        opening(s, f, u, 0.62, upper, if i % 2 == 0 { C(0x7d6c52) } else { C(0x8d8c88) });
        slab(
            s,
            M(Mat::Concrete),
            f,
            [u - 0.75, u + 0.75],
            [upper[0] - 0.14, upper[0]],
            [0.0, 0.09],
        );
    }
}

/// An opening that has been closed, with a low arch of brick over it.
pub fn opening(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], fill: Ink) {
    let spring = top - 0.2;
    let line = arch(u, half, spring, 0.2, 5);
    let over: Vec<_> = line
        .iter()
        .map(|&[x, y]| [u + (x - u) * (1.0 + 0.2 / half), y + 0.24])
        .collect();
    slab(s, fill, f, [u - half, u + half], [foot, spring], [0.0, 0.03]);
    poly(s, fill, f, &line, 0.03);
    band(s, C(0x7c3a2e), f, &line, &over, [0.0, 0.07]);
}
