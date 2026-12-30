//! The deep porch, its columns and square posts, the beam they carry, the steps, and the low wall at the street.

use super::*;

/// The middle of the steps, which is a little to the left of the door.
pub const STEPS: f32 = 0.1;
/// The line of the columns on the portico, and of the corner posts.
const NEAR: f32 = -1.85;
const LINE_V: f32 = -0.15;
const COLUMNS: [f32; 4] = [-4.4, -1.4, 2.0, 5.0];
const R: f32 = 0.42;
/// The wall at the street, and the gap in it for the steps.
const STREET: f32 = -14.0;
const GAP: [f32; 2] = [-1.95, 0.45];

fn round() -> Vec<[f32; 2]> {
    COLUMNS
        .iter()
        .map(|&u| [u, NEAR])
        .chain([[COLUMNS[0], LINE_V], [COLUMNS[3], LINE_V]])
        .collect()
}
fn square() -> [[f32; 2]; 2] {
    [[HOUSE[0] + 0.4, LINE_V], [HOUSE[2] - 0.4, LINE_V]]
}

/// The line of the beam, from the wall at the left round to the wall at the right.
pub fn beam() -> Vec<[f32; 2]> {
    let ([l, _, r, _], v) = (HOUSE, LINE_V - 0.42);
    let (a, b, n) = (COLUMNS[0] - 0.42, COLUMNS[3] + 0.42, NEAR - 0.42);
    vec![[l, v], [a, v], [a, n], [b, n], [b, v], [r, v]]
}

/// The black lamp posts beside the walk.
const LAMPS: [[f32; 2]; 2] = [[-2.6, -5.6], [1.15, -5.6]];

/// Points down the side of the steps, which spread in a curve toward their foot: `[u, height of the step, v]`.
fn cheek(way: f32, i: usize) -> [f32; 3] {
    let t = i as f32 / 5.0;
    let foot = map::ground(SITE.at(STEPS, -4.7));
    [
        STEPS + way * (1.5 + 0.5 * t * t),
        FLOOR + (foot - FLOOR) * t,
        PORTICO[1] - 2.35 * t,
    ]
}

pub fn draw(s: &mut Scene) {
    for c in round() {
        doric(s, &PAINT, &SITE, c, [FLOOR, CAPS], R);
    }
    for c in square() {
        pillar(s, &PAINT, &SITE, c, [FLOOR, CAPS], 0.38);
    }
    let [l, wall, r, _] = HOUSE;
    // The ceiling, just over the bottom of the beam.
    SITE.level(
        s,
        C(0xc6d0cc),
        &[[l, LINE_V], [r, LINE_V], [r, wall], [l, wall]],
        CAPS + 0.35,
        false,
    );
    SITE.level(
        s,
        C(0xc6d0cc),
        &[
            [COLUMNS[0], NEAR],
            [COLUMNS[3], NEAR],
            [COLUMNS[3], LINE_V],
            [COLUMNS[0], LINE_V],
        ],
        CAPS + 0.35,
        false,
    );
    // The boards of the foot of the porch.
    let edge = [
        [PORCH[0], PORCH[1]],
        [PORTICO[0], PORCH[1]],
        [PORTICO[0], PORTICO[1]],
        [PORTICO[2], PORTICO[1]],
        [PORTICO[2], PORCH[1]],
        [PORCH[2], PORCH[1]],
    ];
    let (left, right) = (
        [edge[0], edge[1], edge[2], [STEPS - 1.5, edge[2][1]]],
        [[STEPS + 1.5, edge[2][1]], edge[3], edge[4], edge[5]],
    );
    for line in [left, right] {
        SITE.run(s, SHADE, &line, [0.0, 0.05], [FLOOR - 0.32, FLOOR - 0.1]);
    }
    steps_side(s);
    street(s);
    for [u, v] in LAMPS {
        let y = map::ground(SITE.at(u, v));
        SITE.cuboid(
            s,
            C(0x1d2021),
            [u - 0.1, u + 0.1],
            [y - 0.05, y + 0.35],
            [v - 0.1, v + 0.1],
        );
        SITE.cuboid(
            s,
            C(0x1d2021),
            [u - 0.035, u + 0.035],
            [y + 0.35, y + 2.25],
            [v - 0.035, v + 0.035],
        );
        lantern(s, SITE.p3(u, y + 2.25, v), y + 2.65);
    }
}

/// The sloping walls beside the steps, an urn on each, and curved iron rails.
fn steps_side(s: &mut Scene) {
    for way in [-1.0, 1.0] {
        let points: Vec<_> = (0..=5).map(|i| cheek(way, i)).collect();
        for w in points.windows(2) {
            let ([u0, y0, v0], [u1, y1, v1]) = (w[0], w[1]);
            let (f, half) = if way > 0.0 {
                SITE.between([u1, v1], [u0, v0])
            } else {
                SITE.between([u0, v0], [u1, v1])
            };
            let (a, b) = if way > 0.0 { (y1, y0) } else { (y0, y1) };
            let shape = [[-half, FOOT], [half, FOOT], [half, b + 0.12], [-half, a + 0.12]];
            prism(s, WHITE, f, &shape, [-0.12, 0.14]);
            poly(
                s,
                WHITE,
                Face {
                    right: -f.right,
                    out: -f.out,
                    ..f
                },
                &shape.map(|[u, v]| [-u, v]),
                0.12,
            );
        }
        let line: Vec<_> = points.iter().map(|&[u, y, v]| [u, y + 0.1, v]).collect();
        iron_rail(s, &SITE, &line);
        let u = STEPS + way * 2.35;
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.34, u + 0.34],
            [FOOT, FLOOR - 0.02],
            [PORTICO[1] - 0.72, PORTICO[1] - 0.04],
        );
        urn(s, C(0x1d2021), SITE.p3(u, FLOOR - 0.02, PORTICO[1] - 0.38), 0.75);
    }
}

/// The plastered wall along the street. The steps between its ends are part of the ground.
fn street(s: &mut Scene) {
    let top = 36.15;
    for u in [[-11.0, GAP[0]], [GAP[1], 11.0]] {
        SITE.cuboid(s, WHITE, u, [FOOT - 0.4, top - 0.08], [STREET, STREET + 0.25]);
        SITE.cuboid(
            s,
            SHADE,
            [u[0] - 0.02, u[1] + 0.02],
            [top - 0.08, top],
            [STREET - 0.03, STREET + 0.28],
        );
    }
    for u in [GAP[0] - 0.11, GAP[1] + 0.11] {
        let f = SITE.right(u);
        let shape = [
            [STREET + 0.29, FOOT],
            [-10.0, FOOT],
            [-10.0, 37.35],
            [-10.6, 37.35],
            [STREET + 0.29, top - 0.01],
        ];
        prism(s, WHITE, f, &shape, [-0.11, 0.11]);
        poly(
            s,
            WHITE,
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            0.11,
        );
    }
}
