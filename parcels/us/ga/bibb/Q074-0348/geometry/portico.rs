//! The small portico with its fluted columns, the steps, and the balcony on brackets.

use super::*;

/// Where the steps begin.
pub const STEPS: f32 = 302.5;
const ROW: f32 = 300.42;
const COLUMNS: [f32; 4] = [MIDDLE - 1.72, MIDDLE - 0.86, MIDDLE + 0.86, MIDDLE + 1.72];
const CAPS: f32 = 26.0;
/// The front of the balcony, and of the part of it over the portico.
const EDGE: f32 = 299.0;
const NOSE: f32 = 300.85;
/// The flat piers of the ground floor.
const PIERS: [f32; 4] = [WEST + 0.22, -404.65, -395.05, EAST - 0.22];

const SIGN: [f32; 2] = [-403.0, 303.4];

/// The height of the flight of steps at a place along it.
fn tread(z: f32) -> f32 {
    let foot = map::ground(Vec2::new(MIDDLE, STEPS));
    foot + (FLOOR - foot) * ((STEPS - z) / (STEPS - PORCH[3])).clamp(0.0, 1.0)
}

/// A thin fluted column.
fn column(s: &mut Scene, x: f32) {
    const FLUTES: usize = 14;
    let c = Vec3::new(x, 0.0, ROW);
    let (low, high) = (FLOOR + 0.12, CAPS - 0.22);
    let point = |i: usize, y: f32| {
        let a = std::f32::consts::TAU * i as f32 / (2 * FLUTES) as f32;
        let r = 0.155 - 0.022 * (y - low) / (high - low) - if i % 2 == 1 { 0.016 } else { 0.0 };
        c + Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..2 * FLUTES {
        let corners = [point(i, low), point(i + 1, low), point(i + 1, high), point(i, high)];
        let middle = corners.iter().sum::<Vec3>() / 4.0;
        sheet3(
            s,
            if i % 2 == 0 { CREAM } else { SHADE },
            &corners,
            middle + (middle - c).with_y(0.0) * 900.0,
        );
    }
    lathe(
        s,
        CREAM,
        [x, ROW],
        &[(FLOOR, 0.19), (FLOOR + 0.07, 0.19), (FLOOR + 0.12, 0.155)],
        16,
        0.0,
    );
    lathe(
        s,
        CREAM,
        [x, ROW],
        &[
            (high, 0.15),
            (high + 0.03, 0.15),
            (high + 0.05, 0.135),
            (high + 0.14, 0.2),
            (high + 0.15, 0.2),
        ],
        16,
        0.0,
    );
    cube(
        s,
        CREAM,
        [x - 0.21, x + 0.21],
        [CAPS - 0.07, CAPS],
        [ROW - 0.21, ROW + 0.21],
    );
}

pub fn draw(s: &mut Scene) {
    for x in COLUMNS {
        column(s, x);
    }
    // The beam on three sides, its cornice, and the ceiling.
    let (a, b) = (MIDDLE - 1.95, MIDDLE + 1.95);
    let nose = ROW + 0.23;
    cube(s, CREAM, [a, b], [CAPS, 26.5], [ROW - 0.2, nose]);
    for x in [[a, a + 0.43], [b - 0.43, b]] {
        cube(s, CREAM, x, [CAPS, 26.5], [FRONT, ROW - 0.2]);
    }
    let ceiling = [[a, FRONT], [b, FRONT], [b, ROW], [a, ROW]].map(|[x, z]| Vec3::new(x, 26.4, z));
    sheet3(s, SHADE, &ceiling, Vec3::new(MIDDLE, -900.0, 299.0));
    cube(s, CREAM, [a - 0.1, b + 0.1], [26.5, 26.6], [FRONT, nose + 0.1]);
    cube(s, CREAM, [a - 0.2, b + 0.2], [26.6, UPPER], [FRONT, NOSE + 0.05]);
    // The balcony at both sides.
    for x in [[WEST - 0.08, a - 0.2], [b + 0.2, EAST + 0.08]] {
        cube(s, CREAM, x, [26.62, UPPER], [FRONT, EDGE + 0.08]);
        cube(s, SHADE, x, [26.55, 26.62], [FRONT, EDGE]);
    }
    rails(s);
    // Two rows of small vents in its foot of brick.
    let [x0, _, x1, z1] = PORCH;
    let along: Vec<f32> = (0..9).map(|i| FRONT + 0.45 + i as f32 * 0.24).collect();
    let beside: Vec<f32> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|way| (0..4).map(move |i| MIDDLE + way * (1.05 + i as f32 * 0.22)))
        .collect();
    for (f, places) in [
        (west(x0), along.clone()),
        (east(x1), along.iter().map(|z| -z).collect()),
        (south(z1), beside),
    ] {
        for u in places {
            for y in [FLOOR - 0.72, FLOOR - 0.96] {
                panel(s, C(0x2b2422), f, [u - 0.05, u + 0.05], [y - 0.045, y + 0.045], 0.006);
            }
        }
    }
    let f = south(FRONT);
    for x in PIERS {
        slab(s, CREAM, f, [x - 0.21, x + 0.21], [FLOOR, 25.85], [0.0, 0.07]);
        slab(s, CREAM, f, [x - 0.27, x + 0.27], [25.75, 25.95], [0.0, 0.12]);
        // The bracket curves out to the edge of the balcony.
        let side = Face::new(Vec3::new(x, 0.0, FRONT), -Vec3::X);
        prism(
            s,
            CREAM,
            side,
            &[
                [0.0, 25.95],
                [0.14, 25.95],
                [0.2, 26.15],
                [0.42, 26.36],
                [0.9, 26.46],
                [0.9, 26.56],
                [0.0, 26.56],
            ],
            [-0.15, 0.15],
        );
    }
    for x in [COLUMNS[0], COLUMNS[3]] {
        slab(s, CREAM, f, [x - 0.2, x + 0.2], [FLOOR, CAPS], [0.0, 0.07]);
    }
    // A lantern on a rod.
    let p = [MIDDLE, 299.4];
    drum(s, M(Mat::Charcoal), p, (25.55, 0.01), (26.4, 0.01), 4, 0.0);
    drum(s, M(Mat::LitGlass), p, (25.12, 0.06), (25.42, 0.11), 6, 0.0);
    drum(s, M(Mat::Charcoal), p, (25.42, 0.13), (25.56, 0.02), 6, 0.0);
    // The board on the lawn is left plain.
    let y = map::ground(Vec2::from(SIGN));
    let f = south(SIGN[1]).moved(SIGN[0], 0.0, 0.0);
    slab(s, CREAM, f, [-0.3, 0.3], [y + 0.55, y + 1.75], [-0.03, 0.03]);
    for u in [-0.32, 0.28] {
        slab(s, CREAM, f, [u, u + 0.04], [y - 0.3, y + 1.85], [-0.035, 0.035]);
    }
}

fn rails(s: &mut Scene) {
    let (a, b) = (MIDDLE - 2.03, MIDDLE + 2.03);
    let (w, e) = (WEST + 0.02, EAST - 0.02);
    iron::rail(s, south(EDGE), [w, a], UPPER);
    iron::rail(s, south(EDGE), [b, e], UPPER);
    iron::rail(s, south(NOSE), [a, b], UPPER);
    for (x, z) in [
        (w, [FRONT, EDGE]),
        (e, [FRONT, EDGE]),
        (a, [EDGE, NOSE]),
        (b, [EDGE, NOSE]),
    ] {
        iron::rail(s, west(x), z, UPPER);
        for z in z {
            if z > FRONT + 0.1 {
                iron::post(s, [x, z], UPPER);
            }
        }
    }
    // Between the columns, and down the steps.
    for way in [-1.0, 1.0] {
        let (near, far) = (MIDDLE + way * 0.86, MIDDLE + way * 1.72);
        iron::rail(s, south(ROW), [near.min(far) + 0.16, near.max(far) - 0.16], FLOOR);
        iron::rail(s, west(far), [FRONT + 0.02, ROW - 0.16], FLOOR);
        let f = west(MIDDLE + way * 0.88);
        let (from, to) = (ROW + 0.17, STEPS - 0.02);
        for (lift, wide) in [(0.86, 0.04), (0.74, 0.02), (0.1, 0.025)] {
            bar(
                s,
                GREEN,
                f,
                [PORCH[3], FLOOR + lift],
                [to, tread(to) + lift],
                wide,
                [-0.015, 0.015],
            );
        }
        let count = 13;
        for i in 0..=count {
            let z = from + (to - from) * i as f32 / count as f32;
            let y = tread(z);
            slab(s, GREEN, f, [z - 0.01, z + 0.01], [y - 0.1, y + 0.86], [-0.01, 0.01]);
            if i < count {
                ring(s, GREEN, f, [z + 0.07, y + 0.4], 0.035, 0.055, [-0.006, 0.006]);
            }
        }
        iron::post(s, [MIDDLE + way * 0.88, to], tread(to) - 0.02);
    }
}
