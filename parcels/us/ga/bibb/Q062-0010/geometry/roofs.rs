//! The roofs of split shakes, what fills the walls between them, the ceilings and the chimney. Places are `[u, v]`.

use super::*;

/// A slope: its eave from one end to the other, and its ridge in the same order, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

/// The left end of the roof over the foyer, and the outer walls that the other roofs reach over.
const STEP: f32 = -1.02;
const LEFT: f32 = -8.47;
const WING: f32 = 2.8;
/// The ridges: over the living room, over the foyer, over the front bedroom, and that of the back wing along `v`.
const LONG: [f32; 2] = [2.55, 36.12];
const FOYER: [f32; 2] = [3.4, 36.66];
const BEDS: [f32; 2] = [-1.33, 37.42];
const SPINE: [f32; 2] = [4.89, 37.52];

fn slopes() -> Vec<(Slope, bool)> {
    let along =
        |[u0, u1]: [f32; 2], [v, y]: [f32; 2], [a, b]: [f32; 2]| [[u0, y, v], [u1, y, v], [u1, b, a], [u0, b, a]];
    let (near, far) = (2.75, 9.58);
    let eave = 36.66;
    // Where the ridge of the front bedroom's roof meets the eaves of the back wing.
    let meet = BEDS[0] + (BEDS[1] - eave) / 0.63;
    vec![
        (along([LEFT, STEP], [-0.3, 34.35], LONG), true),
        (along([LEFT, STEP], [5.45, 34.36], LONG), true),
        (along([STEP, WING + 0.18], [-1.78, 33.45], FOYER), true),
        (along([STEP, WING + 0.18], [4.1, 36.24], FOYER), true),
        (along([near, far], [-3.98, 35.62], BEDS), true),
        (along([7.0, far], [2.85, 34.79], BEDS), true),
        // What is left of the back slope at both sides of the back wing.
        (
            [
                [near, eave, meet],
                [near, eave, meet],
                [SPINE[0], BEDS[1], BEDS[0]],
                [near, BEDS[1], BEDS[0]],
            ],
            false,
        ),
        (
            [
                [7.0, eave, meet],
                [7.0, eave, meet],
                [7.0, BEDS[1], BEDS[0]],
                [SPINE[0], BEDS[1], BEDS[0]],
            ],
            false,
        ),
        (
            [
                [near, eave, meet],
                [near, eave, 7.42],
                [SPINE[0], SPINE[1], 7.42],
                [SPINE[0], SPINE[1], BEDS[0]],
            ],
            true,
        ),
        (
            [
                [7.03, eave, meet],
                [7.03, eave, 7.42],
                [SPINE[0], SPINE[1], 7.42],
                [SPINE[0], SPINE[1], BEDS[0]],
            ],
            true,
        ),
    ]
}

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([245.0, 397.0, 640.0, 640.0]), 36.0),
        (area([640.0, 446.0, 855.0, 640.0]), 36.5),
        (area([855.0, 270.0, 1060.0, 640.0]), 37.3),
        (area([855.0, 640.0, 1195.0, 850.0]), 37.1),
        (area([1060.0, 515.0, 1195.0, 640.0]), 35.8),
    ]
}

/// Shakes in courses, each a little over the one below it, of uneven wood.
fn shakes(s: &mut Scene, slope: &Slope, edges: bool, dice: &mut Dice) {
    let c = slope.map(|[u, y, v]| SITE.p3(u, y, v));
    let up = Vec3::Y * 500.0;
    let long = (c[3] - c[0]).length().max((c[2] - c[1]).length());
    let count = (long / 0.27).round().max(2.0) as usize;
    let edge = |t: f32| [c[0].lerp(c[3], t), c[1].lerp(c[2], t)];
    let inks = [C(0x6f665b), C(0x7a7064), C(0x645a50), C(0x82776a), C(0x6a5f52)];
    let raise = Vec3::Y * 0.03;
    let out = (c[0] - c[3])
        .with_y(0.0)
        .normalize_or((c[1] - c[2]).with_y(0.0).normalize_or(Vec3::X))
        * 500.0;
    for i in 0..count {
        let ([a, b], [p, q]) = (edge(i as f32 / count as f32), edge((i + 1) as f32 / count as f32));
        let wide = (b - a).length().max((q - p).length());
        let parts = (wide / 0.8).ceil().max(1.0) as usize;
        for k in 0..parts {
            let (t, w) = (k as f32 / parts as f32, (k + 1) as f32 / parts as f32);
            let ink = inks[(dice.roll() * 5.0) as usize % 5];
            let corners = [a.lerp(b, t) + raise, a.lerp(b, w) + raise, p.lerp(q, w), p.lerp(q, t)];
            sheet3(s, ink, &corners, corners[0] + up);
            sheet3(
                s,
                C(0x4a4038),
                &[
                    corners[0],
                    corners[1],
                    corners[1] - raise * 1.05,
                    corners[0] - raise * 1.05,
                ],
                corners[0] + out,
            );
        }
    }
    let deep = Vec3::Y * 0.11;
    let below = c.map(|p| p - deep);
    sheet3(s, C(0x5d4b3e), &below, below[0] - up);
    if edges {
        // The boards along the eave and up both ends.
        sheet3(s, C(0x57443a), &[c[0], c[1], below[1], below[0]], c[0] + out);
        for (i, j, way) in [(0, 3, c[0] - c[1]), (1, 2, c[1] - c[0])] {
            sheet3(
                s,
                C(0x57443a),
                &[c[i] + raise, c[j] + raise, below[j], below[i]],
                c[i] + way.normalize_or(Vec3::X) * 500.0,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(19);
    for (slope, edges) in slopes() {
        shakes(s, &slope, edges, &mut dice);
    }
    // The caps of the ridges.
    for (r, y) in [
        ([LEFT, LONG[0] - 0.13, STEP, LONG[0] + 0.13], LONG[1]),
        ([STEP, FOYER[0] - 0.13, WING, FOYER[0] + 0.13], FOYER[1]),
        ([2.75, BEDS[0] - 0.13, 9.58, BEDS[0] + 0.13], BEDS[1]),
        ([SPINE[0] - 0.13, BEDS[0], SPINE[0] + 0.13, 7.42], SPINE[1]),
    ] {
        SITE.cuboid(s, C(0x6a5f52), [r[0], r[2]], [y - 0.05, y + 0.045], [r[1], r[3]]);
    }
    between(s);
    ceilings(s);
    chimney(s);
    pipes(s);
}

/// The boarded walls that stand out of one roof over another, and the small doors to the attic from the deck.
fn between(s: &mut Scene) {
    let edge = STEP + 0.012;
    let left = SITE.left(edge);
    let shape = [
        [-2.4, 35.95],
        [-2.55, 36.08],
        [-FOYER[0], FOYER[1] - 0.12],
        [-3.98, 36.2],
        [-3.98, 35.0],
        [-2.75, 35.9],
    ];
    prism(s, BOARD, left, &shape, [-0.1, 0.0]);
    let right = SITE.right(STEP + 0.02);
    prism(
        s,
        BOARD,
        right,
        &[[3.98, 34.1], [5.38, 34.1], [5.38, 34.3], [3.98, 35.18]],
        [-0.06, 0.0],
    );
    // The wall behind the deck.
    let (a, b, wall) = (right_of(640.0), right_of(855.0), 3.74);
    let f = SITE.behind(wall);
    prism(
        s,
        BOARD,
        f,
        &[[-b, REAR - 0.1], [-a, REAR - 0.1], [-a, 36.32], [-b, 36.32]],
        [-0.1, 0.0],
    );
    let mut y = REAR + 0.2;
    while y < 36.2 {
        for [p, q] in runs::spans(
            [-b + 0.01, -a - 0.01],
            DOORS
                .iter()
                .filter(|_| y < REAR + 1.7)
                .map(|d| [-d[1] - 0.09, -d[0] + 0.09]),
        ) {
            slab(s, C(0x3d3029), f, [p, q], [y, y + 0.025], [-0.01, 0.014]);
        }
        y += 0.2;
    }
    for [p, q] in DOORS {
        slab(
            s,
            CASING,
            f,
            [-q - 0.07, -p + 0.07],
            [REAR + 0.02, REAR + 1.66],
            [-0.01, 0.024],
        );
        slab(s, C(0x7d7263), f, [-q, -p], [REAR + 0.04, REAR + 1.6], [0.0, 0.042]);
        slab(
            s,
            C(0x92877a),
            f,
            [-q + 0.1, -p - 0.1],
            [REAR + 0.2, REAR + 1.45],
            [0.0, 0.056],
        );
        slab(
            s,
            BLACK,
            f,
            [-q + 0.03, -q + 0.06],
            [REAR + 0.85, REAR + 0.95],
            [0.04, 0.075],
        );
    }
    // The side of the back wing over the roof of the bath.
    let f = SITE.right(right_of(1066.0));
    let mut y = 35.03;
    while y < 36.5 {
        let from = ((BEDS[1] - y) / 0.63 + BEDS[0]).max(-0.05);
        slab(
            s,
            C(0x3d3029),
            f,
            [from.min(2.55), 2.58],
            [y, y + 0.025],
            [-0.01, 0.014],
        );
        y += 0.2;
    }
}

/// The low doors of the attic: from and to along `u`.
pub const DOORS: [[f32; 2]; 2] = [[-0.55, 0.25], [1.3, 2.1]];

fn ceilings(s: &mut Scene) {
    let white = C(0xdad6c9);
    let level = |s: &mut Scene, [x0, y0, x1, y1]: [f32; 4], y: f32| {
        SITE.level(
            s,
            white,
            &[on([x0, y0]), on([x1, y0]), on([x1, y1]), on([x0, y1])],
            y,
            false,
        );
    };
    for (r, y) in [
        ([246.0, 399.0, 644.0, 638.0], HIGH),
        ([644.0, 450.0, 850.0, 638.0], HIGH - 0.003),
        ([642.0, 207.0, 850.0, 450.0], HIGH - 0.006),
        ([850.0, 272.0, 1058.0, 450.0], COOK),
        ([850.0, 450.0, 1058.0, 514.0], COOK - 0.13),
        ([857.0, 515.0, 922.0, 640.0], SLEEP + 0.004),
        ([922.0, 588.0, 1060.0, 640.0], SLEEP),
        ([857.0, 640.0, 1193.0, 848.0], SLEEP + 0.002),
        ([990.0, 505.0, 1060.0, 588.0], REST + 0.004),
        ([857.0, 272.0, 1058.0, 510.0], REST),
        ([1060.0, 562.0, 1193.0, 640.0], 35.22),
        ([1060.0, 517.0, 1193.0, 562.0], TUB - 0.05),
        ([922.0, 517.0, 1193.0, 648.0], 32.66),
        ([857.0, 648.0, 1193.0, 848.0], 32.66),
    ] {
        level(s, r, y);
    }
    cube_on(s, white, [913.0, 504.4, 1049.0, 516.0], [33.78, 33.95]);
    // The drops between ceilings of different heights.
    cube_on(s, white, [990.0, 588.0, 1055.0, 590.0], [SLEEP + 0.006, REST + 0.05]);
    cube_on(s, white, [1064.0, 557.0, 1186.0, 561.0], [TUB - 0.11, 35.26]);
    // The cove with its row of small blocks in the living room, the foyer and the dining room.
    let mut cove = |[x0, y0, x1, y1]: [f32; 4]| {
        let y = HIGH - 0.008;
        for (f, [a, b]) in [
            (SITE.behind(in_from(y1)), [-right_of(x1), -right_of(x0)]),
            (SITE.facing(in_from(y0)), [right_of(x0), right_of(x1)]),
            (SITE.right(right_of(x0)), [in_from(y1), in_from(y0)]),
            (SITE.left(right_of(x1)), [-in_from(y0), -in_from(y1)]),
        ] {
            slab(s, WHITE, f, [a, b], [y - 0.05, y], [0.0, 0.15]);
            slab(s, WHITE, f, [a, b], [y - 0.1, y - 0.05], [0.0, 0.1]);
            slab(s, WHITE, f, [a, b], [y - 0.2, y - 0.1], [0.0, 0.03]);
            let count = ((b - a) / 0.075) as usize;
            for i in 1..count {
                let u = a + (b - a) * i as f32 / count as f32;
                slab(
                    s,
                    C(0xcfcabd),
                    f,
                    [u - 0.018, u + 0.018],
                    [y - 0.14, y - 0.1],
                    [0.028, 0.07],
                );
            }
        }
    };
    cove([256.0, 408.0, 632.5, 629.0]);
    cove([654.5, 455.5, 844.0, 591.5]);
    cove([651.0, 216.0, 844.0, 444.0]);
}

/// The chimney is wide at its foot and draws in over the eaves.
fn chimney(s: &mut Scene) {
    let (out, face) = (right_of(219.0), right_of(245.0) + 0.02);
    let (wide, slim) = ([in_from(573.0), in_from(457.0)], [in_from(552.0), in_from(488.0)]);
    let y = [29.6, 34.0, 34.75, 36.75];
    SITE.cuboid(s, BRICK, [out, face], [y[0], y[1]], wide);
    SITE.cuboid(s, BRICK, [out + 0.004, face + 0.1], [y[1] - 0.1, y[3]], slim);
    let (ends, soot) = ([wide[0], wide[1]], C(0x7b4d3d));
    for (a, b) in [(ends[0], slim[0]), (ends[1], slim[1])] {
        let corners = [
            SITE.p3(out, y[1], a),
            SITE.p3(face, y[1], a),
            SITE.p3(face, y[2], b),
            SITE.p3(out, y[2], b),
        ];
        sheet3(s, soot, &corners, corners[0] + Vec3::Y * 500.0);
        for (u, way) in [(out, -500.0), (face, 500.0)] {
            sheet3(
                s,
                BRICK,
                &[SITE.p3(u, y[1], a), SITE.p3(u, y[1], b), SITE.p3(u, y[2], b)],
                SITE.p3(u + way, y[1], a),
            );
        }
    }
    // Courses of brick, drawn as thin lines.
    let f = SITE.left(out);
    let line = C(0x6d4436);
    let mut h = 30.9;
    while h < y[3] - 0.05 {
        let [a, b] = if h < y[1] {
            wide
        } else if h > y[2] {
            slim
        } else {
            let t = (h - y[1]) / (y[2] - y[1]);
            [wide[0] + (slim[0] - wide[0]) * t, wide[1] + (slim[1] - wide[1]) * t]
        };
        slab(s, line, f, [-b + 0.01, -a - 0.01], [h, h + 0.012], [-0.01, 0.006]);
        h += 0.15;
    }
    let middle = (slim[0] + slim[1]) / 2.0;
    for (more, [a, b]) in [(0.05, [36.75, 36.84]), (0.09, [36.84, 36.94])] {
        SITE.cuboid(
            s,
            soot,
            [out - more, face + 0.1 + more],
            [a, b],
            [slim[0] - more, slim[1] + more],
        );
    }
    let half = (slim[1] - slim[0]) / 2.0;
    for (a, b, y) in [(half + 0.05, half - 0.16, [36.94, 37.08])] {
        let (u0, u1) = (out - 0.05, face + 0.15);
        let foot = [[u0, middle - a], [u1, middle - a], [u1, middle + a], [u0, middle + a]];
        let head = [
            [u0 + 0.16, middle - b],
            [u1 - 0.16, middle - b],
            [u1 - 0.16, middle + b],
            [u0 + 0.16, middle + b],
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let c = [
                SITE.p3(foot[i][0], y[0], foot[i][1]),
                SITE.p3(foot[j][0], y[0], foot[j][1]),
                SITE.p3(head[j][0], y[1], head[j][1]),
                SITE.p3(head[i][0], y[1], head[i][1]),
            ];
            sheet3(s, C(0x8d877c), &c, c[0] + Vec3::Y * 500.0);
        }
        SITE.level(s, C(0x231e1c), &head, y[1], true);
    }
}

/// The down pipes: places and the height of their heads.
pub const DOWN: [([f32; 2], f32); 4] = [
    ([2.92, -1.7], 33.3),
    ([9.38, 2.68], 34.6),
    ([6.9, 7.24], 36.5),
    ([2.9, 7.24], 36.5),
];

fn pipes(s: &mut Scene) {
    let ink = C(0xb9b3a4);
    for ([u, v], high) in DOWN {
        SITE.cuboid(
            s,
            ink,
            [u - 0.035, u + 0.035],
            [map::ground(SITE.at(u, v)) - 0.02, high],
            [v - 0.035, v + 0.035],
        );
    }
    // The vent of the kitchen and the louvre in the gable over the garage.
    drum(
        s,
        M(Mat::Metal),
        SITE.at(5.9, 1.9).to_array(),
        (36.9, 0.07),
        (37.75, 0.07),
        10,
        0.0,
    );
    drum(
        s,
        M(Mat::Metal),
        SITE.at(5.9, 1.9).to_array(),
        (37.75, 0.13),
        (37.83, 0.02),
        10,
        0.0,
    );
    let f = SITE.right(right_of(1195.0));
    slab(s, CASING, f, [-1.68, -0.98], [35.9, 36.85], [-0.01, 0.03]);
    for i in 0..9 {
        let y = 35.97 + 0.095 * i as f32;
        slab(s, C(0x8d8172), f, [-1.62, -1.04], [y, y + 0.05], [0.02, 0.045]);
    }
}
