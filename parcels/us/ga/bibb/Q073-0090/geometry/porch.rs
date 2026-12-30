//! The porch: slim square posts on tall feet, the beam, its brick foot with lattice, and the brick steps.

use super::*;

/// Half the way between the two posts at the steps.
const GATE: f32 = 1.55;

fn posts() -> Vec<[f32; 2]> {
    let (v, u) = (PORCH[1] + 0.25, PORCH[2] - 0.25);
    let front = [PORCH[0] + 0.25, -5.9, DOOR - GATE, DOOR + GATE, 2.7, 5.2, u].map(|u| [u, v]);
    front.into_iter().chain([3.3, 6.3, 9.2, 11.9].map(|v| [u, v])).collect()
}

/// The line of the beam, from the left end of the porch to the back of its right side.
fn line() -> [[f32; 2]; 4] {
    [
        [PORCH[0] + 0.25, HOUSE[1]],
        [PORCH[0] + 0.25, PORCH[1] + 0.25],
        [PORCH[2] - 0.25, PORCH[1] + 0.25],
        [PORCH[2] - 0.25, SIDE[3]],
    ]
}

pub fn draw(s: &mut Scene) {
    for [u, v] in posts() {
        pillar(s, &PAINT, &SITE, [u, v], [44.75, BEAM], 0.125);
        SITE.cuboid(s, WHITE, [u - 0.17, u + 0.17], [FLOOR, 44.65], [v - 0.17, v + 0.17]);
        SITE.cuboid(s, SHADE, [u - 0.2, u + 0.2], [44.65, 44.75], [v - 0.2, v + 0.2]);
        // Cut brackets spread from the head of each post along the beam.
        let along = if v < 1.0 { SITE.facing(v) } else { SITE.right(u) };
        let at = if v < 1.0 { u } else { v };
        for way in [-1.0, 1.0] {
            if (v < 1.0 && (at + way < PORCH[0] || at + way > PORCH[2])) || at + way > SIDE[3] {
                continue;
            }
            prism(
                s,
                WHITE,
                along,
                &[
                    [at + way * 0.15, BEAM - 0.36],
                    [at + way * 0.2, BEAM - 0.2],
                    [at + way * 0.42, BEAM - 0.1],
                    [at + way * 0.46, BEAM],
                    [at + way * 0.15, BEAM],
                ],
                [-0.06, 0.06],
            );
        }
    }
    let line = line();
    for (paint, out, y) in [
        (WHITE, [-0.15, 0.15], [BEAM, 47.62]),
        (SHADE, [-0.15, 0.22], [47.62, 47.68]),
        (WHITE, [-0.15, 0.38], [47.74, 47.86]),
        (SHADE, [-0.15, 0.48], [47.86, LOW]),
    ] {
        SITE.run(s, paint, &line, out, y);
    }
    SITE.run(s, WHITE, &line, [-0.15, 0.15], [47.68, 47.74]);
    let [a, v, b, wall] = PORCH;
    let ceiling = C(0xb9c9c6);
    SITE.level(
        s,
        ceiling,
        &[
            [a + 0.25, v + 0.25],
            [b - 0.25, v + 0.25],
            [b - 0.25, wall],
            [a + 0.25, wall],
        ],
        BEAM + 0.2,
        false,
    );
    SITE.level(
        s,
        ceiling,
        &[
            [SIDE[0], wall],
            [b - 0.25, wall],
            [b - 0.25, SIDE[3]],
            [SIDE[0], SIDE[3]],
        ],
        BEAM + 0.2,
        false,
    );
    // Its roof rises a little to the walls.
    let slate = C(0x7a7a7c);
    let (l, r, n) = (a - 0.23, b + 0.23, v - 0.23);
    let (low, high) = (LOW + 0.004, LOW + 0.3);
    SITE.slope(
        s,
        [slate, WHITE],
        &[[l, low, n], [r, low, n], [SIDE[0], high, wall], [l, high, wall]],
    );
    SITE.slope(
        s,
        [slate, WHITE],
        &[
            [r, low, n],
            [r, low, SIDE[3]],
            [SIDE[0], high, SIDE[3]],
            [SIDE[0], high, wall],
        ],
    );
    base(s);
    steps_side(s);
}

/// Piers of brick under the posts, and crossed laths between them.
fn base(s: &mut Scene) {
    let places = posts();
    for [u, v] in &places {
        SITE.cuboid(
            s,
            BRICK,
            [u - 0.24, u + 0.21],
            [FOOT, FLOOR - 0.16],
            [v - 0.21, v + 0.24],
        );
    }
    let lath = |s: &mut Scene, f: Face, [a, b]: [f32; 2]| {
        let (low, high) = (42.15, FLOOR - 0.18);
        let tall = high - low;
        slab(s, WHITE, f, [a, b], [high - 0.07, high], [0.004, 0.04]);
        let count = ((b - a) / 0.3) as usize;
        for i in 0..count {
            let u = a + (i as f32 + 0.5) * (b - a - tall) / count as f32;
            bar(s, WHITE, f, [u, low], [u + tall, high], 0.045, [0.004, 0.018]);
            bar(s, WHITE, f, [u + tall, low], [u, high], 0.045, [0.02, 0.034]);
        }
    };
    let (front, side) = (SITE.facing(0.15), SITE.right(PORCH[2] - 0.15));
    for w in places[..7].windows(2).filter(|w| (w[0][0] - (DOOR - GATE)).abs() > 0.1) {
        lath(s, front, [w[0][0] + 0.22, w[1][0] - 0.25]);
    }
    for w in places[6..].windows(2) {
        lath(s, side, [w[0][1] + 0.25, w[1][1] - 0.22]);
    }
}

/// The brick piers at each side of the steps, in two levels with stone on top, and the iron rail in the middle.
fn steps_side(s: &mut Scene) {
    for way in [-1.0, 1.0] {
        let u = DOOR + way * 1.6;
        for (v, top) in [([-1.25, -0.02], FLOOR - 0.12), ([-2.3, -1.25], 43.0)] {
            SITE.cuboid(s, BRICK, [u - 0.28, u + 0.28], [FOOT, top - 0.06], v);
            SITE.cuboid(
                s,
                C(0xb9b2a6),
                [u - 0.31, u + 0.31],
                [top - 0.06, top + 0.03],
                [v[0] - 0.03, v[1]],
            );
        }
    }
}
