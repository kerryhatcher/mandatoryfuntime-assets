//! The roofs, their edges and gutters, the gables, the ceilings and the chimney.

use super::*;

/// The ridge runs in from the street: where it is along the front, how high, and how much the roof falls in a metre.
struct Gable {
    ridge: f32,
    high: f32,
    fall: f32,
    /// Its edges, `[u0, v0, u1, v1]`.
    plan: [f32; 4],
}

const MAIN: Gable = Gable {
    ridge: 4.725,
    high: 46.72,
    fall: 0.306,
    plan: [-0.55, -0.3, 10.0, 7.31],
};
const REAR: Gable = Gable {
    ridge: 2.33,
    high: 45.42,
    fall: 0.17,
    plan: [-0.25, 7.23, 4.91, 11.15],
};
const CARPORT: Gable = Gable {
    ridge: 3.72,
    high: 45.6,
    fall: 0.18,
    plan: [0.15, 11.9, 7.29, 19.9],
};

impl Gable {
    fn over(&self, u: f32) -> f32 {
        self.high - (u - self.ridge).abs() * self.fall
    }

    /// From the ridge down to each eave.
    fn sides(&self) -> [[f32; 2]; 2] {
        [[self.ridge, self.plan[0]], [self.ridge, self.plan[2]]]
    }

    /// The end of the roof over a wall, from the height `low` up to the roof.
    fn end(&self, low: f32, [u0, u1]: [f32; 2], drop: f32) -> Vec<[f32; 2]> {
        vec![
            [u0, low],
            [u1, low],
            [u1, self.over(u1) - drop],
            [self.ridge, self.high - drop],
            [u0, self.over(u0) - drop],
        ]
    }
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area(HOUSE), MAIN.high),
        (area(ADDITION), REAR.high),
        (area([0.2, 12.05, 7.05, 19.75]), CARPORT.high),
    ]
}

/// A slope laid in courses that step down, each a little over the one below it.
fn courses(s: &mut Scene, roof: &Gable, count: usize, step: f32, inks: [Ink; 3], under: Ink) {
    let [_, v0, _, v1] = roof.plan;
    let high = Vec3::Y * 500.0;
    for [a, b] in roof.sides() {
        let at = |i: usize| a + (b - a) * i as f32 / count as f32;
        for i in 0..count {
            let (u, w) = (at(i), at(i + 1));
            let (top, low) = (roof.over(u), roof.over(w) + step);
            let sheet = [
                SITE.p3(u, top, v0),
                SITE.p3(u, top, v1),
                SITE.p3(w, low, v1),
                SITE.p3(w, low, v0),
            ];
            sheet3(s, inks[i * 7 % 3], &sheet, sheet[0] + high);
            // The front of the course.
            let lip = [
                SITE.p3(w, low, v0),
                SITE.p3(w, low, v1),
                SITE.p3(w, low - step - 0.004, v1),
                SITE.p3(w, low - step - 0.004, v0),
            ];
            sheet3(
                s,
                inks[(i * 7 + 1) % 3],
                &lip,
                lip[0] + (SITE.p3(b, 0.0, v0) - SITE.p3(a, 0.0, v0)).normalize() * 500.0,
            );
        }
        let below = [[a, v0], [a, v1], [b, v1], [b, v0]].map(|[u, v]| SITE.p3(u, roof.over(u) - 0.05, v));
        sheet3(s, under, &below, below[0] - high);
        // Its edges at both ends.
        for (v, way) in [(v0, -1.0), (v1, 1.0)] {
            let face = [
                SITE.p3(a, roof.over(a) + 0.01, v),
                SITE.p3(b, roof.over(b) + step, v),
                SITE.p3(b, roof.over(b) - 0.05, v),
                SITE.p3(a, roof.over(a) - 0.05, v),
            ];
            sheet3(s, inks[2], &face, face[0] + SITE.turned(Vec2::Y) * way * 500.0);
        }
    }
}

const TILES: [Ink; 3] = [C(0x4c5b52), C(0x53635a), C(0x46544c)];

pub fn draw(s: &mut Scene) {
    courses(s, &MAIN, 11, 0.035, TILES, WHITE);
    courses(s, &REAR, 4, 0.012, [C(0x8d8f8c), C(0x989a96), C(0x7f7a72)], C(0x9b9b92));
    courses(
        s,
        &CARPORT,
        14,
        0.012,
        [C(0x55575a), C(0x5c5e61), C(0x4f5154)],
        C(0x8d8a80),
    );
    ends(s);
    eaves(s);
    ceilings(s);
    chimney(s);
}

/// The gables of the house, of upright panels, that stand out over the walls, and those of the other roofs.
fn ends(s: &mut Scene) {
    let out = 0.2;
    for (face, turn) in [(SITE.facing(-out), 1.0), (SITE.behind(HOUSE[3] + out), -1.0)] {
        let shape: Vec<_> = MAIN
            .end(SOFFIT + 0.012, [-0.5, 9.95], 0.05)
            .into_iter()
            .map(|[u, y]| [u * turn, y])
            .collect();
        prism(s, GABLE, face, &shape, [-0.05, 0.0]);
        let count = 29;
        for i in 1..count {
            let u = -0.5 + 10.45 * i as f32 / count as f32;
            let top = MAIN.over(u) - 0.055;
            if top > SOFFIT + 0.1 {
                slab(
                    s,
                    JOINT,
                    face,
                    [u * turn - 0.004, u * turn + 0.004],
                    [SOFFIT + 0.016, top],
                    [-0.01, 0.003],
                );
            }
        }
        slab(
            s,
            WHITE,
            face,
            if turn > 0.0 { [-0.5, 9.95] } else { [-9.95, 0.5] },
            [SOFFIT - 0.03, SOFFIT + 0.012],
            [-0.05, 0.012],
        );
    }
    // The cap on the ridge.
    let [_, v0, _, v1] = MAIN.plan;
    SITE.cuboid(
        s,
        C(0x8f9a98),
        [MAIN.ridge - 0.17, MAIN.ridge + 0.17],
        [MAIN.high - 0.05, MAIN.high + 0.045],
        [v0 - 0.02, v1 + 0.02],
    );
    for v in [v0 - 0.02, v1 + 0.02] {
        SITE.cuboid(
            s,
            C(0xaab4b2),
            [MAIN.ridge - 0.24, MAIN.ridge + 0.24],
            [MAIN.high - 0.12, MAIN.high + 0.06],
            [v - 0.03, v + 0.03],
        );
    }
    let lap = C(0xc4c4ba);
    prism(
        s,
        lap,
        SITE.behind(ADDITION[3]),
        &REAR
            .end(FLOOR + 2.26, [0.0, 4.66], 0.055)
            .into_iter()
            .map(|[u, y]| [-u, y])
            .collect::<Vec<_>>(),
        [-0.07, 0.0],
    );
    for (face, turn) in [(SITE.facing(12.05), 1.0), (SITE.behind(19.75), -1.0)] {
        let shape: Vec<_> = CARPORT
            .end(YARD + 2.12, [0.35, 7.05], 0.055)
            .into_iter()
            .map(|[u, y]| [u * turn, y])
            .collect();
        prism(s, lap, face, &shape, [-0.08, 0.0]);
        prism(
            s,
            C(0x8d8a80),
            Face::new(face.p(0.0, 0.0, -0.09), -face.out),
            &shape.iter().map(|[u, y]| [-u, *y]).collect::<Vec<_>>(),
            [-0.005, 0.0],
        );
    }
}

/// The boxed eaves of the house, with their gutters and down pipes.
fn eaves(s: &mut Scene) {
    let [u0, v0, u1, v1] = MAIN.plan;
    let y = SOFFIT - 0.004;
    for r in [
        [u0, v0 + 0.1, 0.004, v1 - 0.1],
        [9.446, v0 + 0.1, u1, v1 - 0.1],
        [0.004, v0 + 0.1, 9.446, 0.004],
        [0.004, 7.006, 9.446, v1 - 0.1],
    ] {
        SITE.level(
            s,
            WHITE,
            &[[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]],
            y,
            false,
        );
    }
    for u in [u0, u1] {
        let way = if u < 0.0 { -1.0 } else { 1.0 };
        let span = |a: f32, b: f32| [u + (a * way).min(b * way), u + (a * way).max(b * way)];
        SITE.cuboid(
            s,
            WHITE,
            span(-0.03, 0.0),
            [SOFFIT - 0.02, SOFFIT + 0.05],
            [v0 + 0.02, v1 - 0.02],
        );
        SITE.cuboid(
            s,
            C(0xc9cbc4),
            span(0.0, 0.11),
            [SOFFIT - 0.03, SOFFIT + 0.075],
            [v0 + 0.01, v1 - 0.01],
        );
        SITE.cuboid(
            s,
            C(0x3a3c3a),
            span(0.015, 0.095),
            [SOFFIT + 0.075, SOFFIT + 0.079],
            [v0 + 0.03, v1 - 0.03],
        );
    }
    for [u, v] in DOWN {
        let edge = if u < 0.0 { u0 - 0.05 } else { u1 + 0.05 };
        SITE.cuboid(
            s,
            C(0xc9cbc4),
            [u - 0.035, u + 0.035],
            [42.0, SOFFIT - 0.07],
            [v - 0.035, v + 0.035],
        );
        SITE.cuboid(
            s,
            C(0xc9cbc4),
            [u.min(edge) - 0.034, u.max(edge) + 0.034],
            [SOFFIT - 0.1, SOFFIT - 0.035],
            [v - 0.034, v + 0.034],
        );
    }
    let [a0, b0, a1, b1] = REAR.plan;
    for u in [a0, a1] {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.02, u + 0.02],
            [REAR.over(u) - 0.13, REAR.over(u) - 0.004],
            [b0 + 0.02, b1 - 0.02],
        );
    }
    let [c0, d0, c1, d1] = CARPORT.plan;
    for u in [c0, c1] {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.02, u + 0.02],
            [CARPORT.over(u) - 0.15, CARPORT.over(u) - 0.004],
            [d0 + 0.02, d1 - 0.02],
        );
    }
}

/// The down pipes at the corners of the house.
pub const DOWN: [[f32; 2]; 3] = [[-0.06, 6.85], [9.51, 6.85], [9.51, 0.16]];

/// Ceilings of light grey panels four feet square in the house, and plain ones behind.
fn ceilings(s: &mut Scene) {
    let y = SOFFIT - 0.006;
    SITE.level(
        s,
        C(0xd3d5d1),
        &[[0.1, 0.1], [9.35, 0.1], [9.35, 6.91], [0.1, 6.91]],
        y,
        false,
    );
    let line = C(0xaeb1ad);
    for i in 1..8 {
        let u = 9.45 * i as f32 / 7.75;
        if u < 9.2 {
            SITE.level(
                s,
                line,
                &[
                    [u - 0.005, 0.16],
                    [u + 0.005, 0.16],
                    [u + 0.005, 6.85],
                    [u - 0.005, 6.85],
                ],
                y - 0.004,
                false,
            );
        }
    }
    for i in 1..6 {
        let v = 1.22 * i as f32;
        SITE.level(
            s,
            line,
            &[
                [0.16, v - 0.005],
                [9.29, v - 0.005],
                [9.29, v + 0.005],
                [0.16, v + 0.005],
            ],
            y - 0.006,
            false,
        );
    }
    SITE.level(
        s,
        C(0xcfcabc),
        &[[0.05, 7.05], [4.61, 7.05], [4.61, 10.85], [0.05, 10.85]],
        FLOOR + 2.255,
        false,
    );
    SITE.level(
        s,
        C(0xa89c84),
        &[[4.45, 12.25], [6.9, 12.25], [6.9, 19.55], [4.45, 19.55]],
        YARD + 2.115,
        false,
    );
}

/// The box of enamelled steel over the furnace.
fn chimney(s: &mut Scene) {
    let (u, v) = (3.4, 4.45);
    let ink = C(0xb4bbba);
    SITE.cuboid(s, ink, [u - 0.27, u + 0.27], [45.9, 47.24], [v - 0.27, v + 0.27]);
    SITE.cuboid(
        s,
        C(0x9fa7a6),
        [u - 0.33, u + 0.33],
        [47.24, 47.38],
        [v - 0.33, v + 0.33],
    );
    SITE.cuboid(s, C(0x2a2c2c), [u - 0.2, u + 0.2], [47.38, 47.39], [v - 0.2, v + 0.2]);
}
