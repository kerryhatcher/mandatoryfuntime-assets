//! The low white roofs behind their parapets, the steps of the front one, and the metal roof of the newer part.

use super::*;

const SHEET: Ink = C(0xdedcd4);
const RIDGE: [f32; 2] = [0.35, 12.3];
/// The steps of the front: from, to, and the top.
const STEPS: [[f32; 3]; 5] = [
    [-8.2, -4.3, 11.75],
    [-4.3, -1.8, 12.28],
    [-1.8, 2.6, 12.86],
    [2.6, 5.1, 12.28],
    [5.1, 8.9, 11.75],
];

pub fn draw(s: &mut Scene) {
    let [fu, fv, right, step] = FRONT;
    let back = MIDDLE[3];
    let line = |u: f32| RIDGE[1] - (u - RIDGE[0]).abs() * 0.128;
    let near = fv + 0.3;
    for [u, a, b] in [[fu, near, step], [MIDDLE[0], step, back], [right, near, back]] {
        SITE.slope(
            s,
            [SHEET, SHEET],
            &[
                [RIDGE[0], RIDGE[1], a],
                [RIDGE[0], RIDGE[1], b],
                [u, line(u), b],
                [u, line(u), a],
            ],
        );
    }
    let end = SITE.behind(back);
    let shape = [
        [-right, TOP - 0.02],
        [-right, line(right)],
        [-RIDGE[0], RIDGE[1]],
        [-MIDDLE[0], line(MIDDLE[0])],
        [-MIDDLE[0], TOP - 0.02],
    ];
    poly(s, BRICK, end, &shape, 0.02);
    // The rear roof falls a little to both sides.
    let (ridge, low) = (3.3, 11.18);
    for u in [REAR[0], right] {
        SITE.slope(
            s,
            [SHEET, SHEET],
            &[
                [ridge, 11.5, back],
                [ridge, 11.5, REAR[3]],
                [u, low, REAR[3]],
                [u, low, back],
            ],
        );
    }
    for [a, b, top] in STEPS {
        wall(s, [a, fv, b, near], top);
        for u in [a, b].into_iter().filter(|_| top > 12.0) {
            let side = if u < RIDGE[0] { 0.13 } else { -0.13 };
            SITE.cuboid(
                s,
                COPING,
                [u + side - 0.11, u + side + 0.11],
                [top + 0.08, top + 0.27],
                [fv + 0.02, near - 0.02],
            );
        }
    }
    let f = SITE.facing(fv);
    for (line, y) in [
        ([-1.35, 2.15], [12.38, 12.48]),
        ([-1.35, -1.23], [11.4, 12.38]),
        ([2.03, 2.15], [11.4, 12.38]),
    ] {
        slab(s, BRICK, f, line, y, [0.0, 0.06]);
    }
    wall(s, [right - 0.3, near, right, REAR[3]], 11.82);
    wall(s, [fu, near, fu + 0.3, step], 11.7);
    wall(s, [fu + 0.3, step - 0.3, MIDDLE[0], step], 11.85);
    wall(s, [MIDDLE[0], step, MIDDLE[0] + 0.3, back], 11.8);
    wall(s, [REAR[0], back, REAR[0] + 0.3, REAR[3]], 11.75);
    wall(s, [REAR[0] + 0.3, REAR[3] - 0.3, right - 0.3, REAR[3]], 11.75);
    SITE.chimney(s, BRICK, [8.3, 40.7], [0.35, 0.35], [11.2, 12.3]);
    annex(s);
}

/// A parapet over the plan `[u0, v0, u1, v1]`, with tiles along its top.
fn wall(s: &mut Scene, [a, b, c, d]: [f32; 4], top: f32) {
    SITE.cuboid(s, BRICK, [a, c], [TOP - 0.01, top], [b, d]);
    SITE.cuboid(s, COPING, [a - 0.05, c + 0.05], [top, top + 0.09], [b - 0.05, d + 0.05]);
}

fn annex(s: &mut Scene) {
    let [u0, v0, u1, v1] = ANNEX;
    let (metal, low, high) = (C(0x59646a), 9.15, 10.8);
    let (edge, a, b) = (u0 - 0.35, v0 - 0.25, v1 + 0.25);
    SITE.slope(
        s,
        [metal, WHITE],
        &[[edge, low, a], [u1, high, a], [u1, high, b], [edge, low, b]],
    );
    let line = |u: f32| low + (high - low) * (u - edge) / (u1 - edge) - 0.03;
    poly(
        s,
        SIDING,
        SITE.facing(v0),
        &[[u0, 9.08], [u1, 9.08], [u1, line(u1)], [u0, line(u0)]],
        0.0,
    );
    poly(
        s,
        SIDING,
        SITE.behind(v1),
        &[[-u1, 9.08], [-u0, 9.08], [-u0, line(u0)], [-u1, line(u1)]],
        0.0,
    );
    for i in 0..=20 {
        let v = a + (b - a) * i as f32 / 20.0;
        let f = SITE.facing(v);
        bar(
            s,
            C(0x4b555b),
            f,
            [edge, low + 0.02],
            [u1, high + 0.02],
            0.05,
            [-0.012, 0.012],
        );
    }
    SITE.cuboid(s, C(0x4b555b), [edge - 0.1, edge], [low - 0.12, low], [a, b]);
}
