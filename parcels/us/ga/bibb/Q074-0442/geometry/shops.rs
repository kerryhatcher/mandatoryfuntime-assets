//! The ground floor: the corner shop, the lower one in the east, the one at the back, and the stair between them.

use super::*;

const TALL: f32 = SECOND - DEEP;
/// The passage under the stair, from shop to shop.
const PASSAGE: [f32; 2] = [10.32, 11.38];
/// The opening between the two shops on Poplar Street, with steps down to the eastern one.
const STEPS: [f32; 2] = [5.57, 8.0];
/// The stair up: its foot, its landing and its head.
const RISE: [f32; 4] = [15.4, 12.35, 11.4, 8.3];
const HALFWAY: f32 = (FIRST + SECOND) / 2.0;

pub fn build(m: &mut Model) {
    for (y, thick, plan) in cellar::floors_above() {
        m.floor(SITE.outline(&plan), y, thick, Mat::OakFloor, Mat::Concrete);
    }
    // The wall between the shops, the walls beside the stair, and the one before the shop at the back.
    let far = WIDE - THICK;
    partition(
        m,
        Line::Along(PARTY),
        [THICK, HALL[1]],
        [EASTERN, TALL],
        FIRST + 2.3 - EASTERN,
        &[STEPS],
    );
    partition(m, Line::At(HALL[0]), [PARTY, far], [FIRST, TALL], 2.1, &[PASSAGE]);
    partition(m, Line::At(HALL[1]), [2.8, PARTY], [EASTERN, TALL], 2.0, &[]);
    partition(m, Line::At(HALL[1]), [PARTY, far], [FIRST, TALL], 2.1, &[PASSAGE]);
    // Under the stair the passage has walls up to the steps.
    let stair = [HALL[0] + 0.06, HALL[1] - 0.06];
    partition(m, Line::Along(PASSAGE[0] - 0.06), stair, [FIRST, 9.9], 2.0, &[]);
    // The stair to the basement begins behind this one.
    partition(
        m,
        Line::Along(PASSAGE[1] + 0.08),
        stair,
        [FIRST, HALFWAY - 0.17],
        2.05,
        &[[21.32, stair[1]]],
    );
    let v = (HALL[0] + HALL[1]) / 2.0;
    let wide = stair[1] - stair[0] - 0.02;
    flight(m, [RISE[0], v], [RISE[1], v], wide, [FIRST, HALFWAY]);
    m.floor(
        SITE.plan([RISE[2], stair[0], RISE[1], stair[1]]),
        HALFWAY,
        0.16,
        Mat::Pine,
        Mat::Pine,
    );
    flight(m, [RISE[2], v], [RISE[3], v], wide, [HALFWAY, SECOND]);
    // Three steps down to the eastern shop, between low sides.
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    flight(
        m,
        [7.1, middle],
        [PARTY + 0.02, middle],
        STEPS[1] - STEPS[0] - 0.02,
        [EASTERN, FIRST - 0.004],
    );
    for v in [[STEPS[0] - 0.1, STEPS[0]], [STEPS[1], STEPS[1] + 0.1]] {
        m.solid(
            Mat::Pine,
            SITE.plan([7.1, v[0], PARTY - 0.07, v[1]]),
            EASTERN - 0.02,
            FIRST + 0.9,
        );
    }
    // Low platforms behind the eastern windows.
    for u in [[THICK + 0.02, 3.03], [5.37, PARTY - 0.08]] {
        m.solid(
            Mat::Pine,
            SITE.plan([u[0], THICK + 0.02, u[1], street::EAST_DOOR]),
            EASTERN - 0.02,
            FIRST,
        );
    }
    // A wooden post stands in the corner shop.
    m.solid(
        Mat::Pine,
        SITE.plan([11.98, 18.73, 12.22, 18.97]),
        FIRST - 0.02,
        TALL + 0.02,
    );
    // Chimney breasts.
    for r in [[WIDE - 0.6, 14.7, WIDE - THICK, 16.2], [THICK, 15.75, 0.5, 17.15]] {
        let low = if r[0] < 1.0 { EASTERN } else { FIRST };
        m.solid(Mat::Trim, SITE.plan(r), low - 0.02, TALL + 0.02);
    }
    for (u, v) in [
        (12.0, 4.0),
        (12.0, 10.0),
        (12.0, 16.0),
        (4.2, 4.5),
        (4.2, 10.5),
        (4.6, 16.5),
        (11.0, 26.8),
        (5.5, 28.6),
    ] {
        m.light(SITE.at(u, v), TALL - 0.5, 34_000.0, 9.0);
    }
    m.light(SITE.at(14.4, 21.4), TALL - 0.5, 16_000.0, 7.0);
    m.light(SITE.at(10.85, 21.4), 9.0, 5_000.0, 3.0);
}

pub fn draw(s: &mut Scene) {
    let black = C(0x2b2c2e);
    // A bulb in a shade under every lamp.
    for &(at, ..) in MODEL.lights.iter().filter(|l| l.1 > 6_000.0) {
        let c = [at.x, at.z];
        // Those of the low cellar hang close under its ceiling, over everybody's head.
        let k = if at.y < 6.1 { 0.32 } else { 1.0 };
        lathe(
            s,
            black,
            c,
            &[
                (at.y + 0.14 * k, 0.24),
                (at.y + 0.3 * k, 0.08),
                (at.y + 0.36 * k, 0.02),
                (at.y + 0.5 * k, 0.02),
            ],
            12,
            0.0,
        );
        lathe(
            s,
            M(Mat::SignGlow),
            c,
            &[(at.y + 0.08 * k, 0.0), (at.y + 0.12 * k, 0.07), (at.y + 0.2 * k, 0.05)],
            10,
            0.0,
        );
    }
    // Handrails on the walls of the stair.
    for (foot, head, low, high) in [(RISE[0], RISE[1], FIRST, HALFWAY), (RISE[2], RISE[3], HALFWAY, SECOND)] {
        for v in [HALL[0] + 0.09, HALL[1] - 0.09] {
            let (a, b) = (SITE.p3(foot, low + 0.9, v), SITE.p3(head, high + 0.9, v));
            s.mat(Mat::Bark).tilted_block(
                (a + b) / 2.0,
                (b - a).normalize(),
                Vec3::Y,
                Vec3::new(a.distance(b), 0.05, 0.04),
            );
        }
    }
}
