//! The boards, the porch, the roofs, the sunroom with its deck, the outside stair and the garden.

use super::*;
use crate::city::world::{
    house,
    outdoors::{self, up},
    yard,
};

const POSTS: [f32; 4] = [0.12, 2.4, 4.85, WIDE - 0.12];
const FRONT: f32 = -1.6;
const BEAM: [f32; 2] = [31.95, 32.12];
const STEPS: [f32; 2] = [4.95, WIDE - 0.1];
const STEP_FOOT: f32 = -2.7;
const RAILS: [[[f32; 2]; 2]; 4] = [
    [[0.12, FRONT], [2.4, FRONT]],
    [[2.4, FRONT], [4.85, FRONT]],
    [[0.12, FRONT], [0.12, -0.02]],
    [[WIDE - 0.12, FRONT], [WIDE - 0.12, -0.02]],
];
/// The two urns beside the door, and the hedge before the porch: place and size.
const URNS: [[f32; 2]; 2] = [[5.35, -0.36], [7.3, -0.36]];
const HEDGE: [([f32; 2], f32); 4] = [
    ([0.5, -2.55], 0.65),
    ([1.6, -2.6], 0.62),
    ([2.7, -2.6], 0.62),
    ([3.8, -2.6], 0.6),
];
/// The machine under the deck, the dish on its post behind it, and the lids in the path: a round and a square one.
const MACHINE: [f32; 2] = [3.2, 17.75];
const DISH: [f32; 2] = [2.9, 21.9];
const LIDS: [[f32; 2]; 2] = [[7.0, 21.4], [6.9, 22.3]];
/// The rails of the deck: outside, beside the stair, and at the back.
const DECK_RAILS: [[[f32; 2]; 2]; 3] = [
    [[0.5, REAR + 0.05], [0.5, DECK[3]]],
    [[WELL[2] + 0.05, WELL[1] + 0.1], [WELL[2] + 0.05, DECK[3] - 0.05]],
    [[WELL[2] + 0.05, DECK[3] - 0.05], [DECK[2] - 0.03, DECK[3] - 0.05]],
];
/// The white walls of the garden: along the back and along the western side. The eastern one belongs to the yard of 902.
const WALLS: [[[f32; 2]; 2]; 2] = [[[-1.0, 40.0], [9.8, 40.0]], [[9.8, 23.5], [9.8, 40.0]]];
const BLOCKS: f32 = 1.5;
/// The iron fence along the passage on the western side.
const IRON: [[f32; 2]; 2] = [[9.8, 10.0], [9.8, 23.4]];

fn line(ends: &[[f32; 2]]) -> Vec<Vec2> {
    ends.iter().map(|&[u, v]| SITE.at(u, v)).collect()
}

pub fn build(m: &mut Model) {
    m.floor(SITE.plan(PORCH), STOOP, 0.25, Mat::BrownShingle, Mat::Trim);
    m.solid(
        Mat::Stone,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.1, -0.01]),
        27.6,
        STOOP - 0.25,
    );
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    let foot = SITE.at(middle, STEP_FOOT);
    outdoors::steps(
        m,
        foot,
        SITE.at(middle, PORCH[1]),
        STEPS[1] - STEPS[0],
        [map::ground(foot), STOOP],
        Mat::PaintGrey,
    );
    m.light(SITE.at(DOOR, -0.8), STOOP + 2.3, 8_000.0, 5.0);
    // The deck and its stair, and the concrete under them.
    let [u0, v0, u1, v1] = DECK;
    for plan in [[u0, v0, u1, WELL[1]], [WELL[2], WELL[1], u1, v1]] {
        m.floor(SITE.plan(plan), FLOOR - 0.05, 0.2, Mat::BrownShingle, Mat::PaleBlue);
    }
    let middle = (WELL[0] + WELL[2]) / 2.0;
    let foot = SITE.at(middle, WELL[3]);
    outdoors::steps(
        m,
        foot,
        SITE.at(middle, WELL[1]),
        WELL[2] - WELL[0] - 0.14,
        [map::ground(foot), FLOOR - 0.05],
        Mat::BrownShingle,
    );
    for [u, v] in [[0.5, v1], [WELL[2] + 0.05, v1 - 0.05], [2.7, v1 - 0.05]] {
        m.solid(
            Mat::PaleBlue,
            SITE.plan([u - 0.07, v - 0.07, u + 0.07, v + 0.07]),
            FOOT,
            FLOOR - 0.25,
        );
    }
    // The outside stair: steps of concrete, a landing, and steps of steel up to the upper floor.
    let [a, b, c, d, e] = SIDE_STAIR;
    let middle = (SIDE[0] + SIDE[1]) / 2.0;
    let wide = SIDE[1] - SIDE[0];
    let foot = SITE.at(middle, a);
    outdoors::steps(
        m,
        foot,
        SITE.at(middle, b),
        wide,
        [map::ground(foot), SIDE_LANDING],
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([SIDE[0], c, SIDE[1], b]),
        SIDE_LANDING,
        0.15,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.solid(
        Mat::Concrete,
        SITE.plan([SIDE[0] + 0.02, c, SIDE[1] - 0.02, b]),
        FOOT,
        SIDE_LANDING - 0.15,
    );
    outdoors::steps(
        m,
        SITE.at(middle, c),
        SITE.at(middle, d),
        wide,
        [SIDE_LANDING, SECOND - 0.05],
        Mat::Charcoal,
    );
    m.floor(
        SITE.plan([WIDE, e, SIDE[1], d]),
        SECOND - 0.05,
        0.12,
        Mat::Charcoal,
        Mat::Charcoal,
    );
    let rail = SIDE[1] - 0.05;
    outdoors::handrail(
        m,
        SITE.at(rail, a - 0.05),
        SITE.at(rail, b),
        [map::ground(foot), SIDE_LANDING],
        Mat::Charcoal,
    );
    outdoors::handrail(
        m,
        SITE.at(rail, c),
        SITE.at(rail, d),
        [SIDE_LANDING, SECOND - 0.05],
        Mat::Charcoal,
    );
    for [u, v] in [[rail, d - 0.05], [rail, e + 0.05]] {
        m.solid(
            Mat::Charcoal,
            SITE.plan([u - 0.04, v - 0.04, u + 0.04, v + 0.04]),
            27.0,
            SECOND - 0.17,
        );
    }
}

/// The rails round the two landings of the outside stair, with the height that each stands on.
fn landing_rails() -> [([[f32; 2]; 2], f32); 3] {
    let [_, b, c, d, e] = SIDE_STAIR;
    let u = SIDE[1] - 0.05;
    [
        ([[u, c], [u, b]], SIDE_LANDING),
        ([[u, e + 0.05], [u, d]], SECOND - 0.05),
        ([[WIDE + 0.03, e + 0.05], [u, e + 0.05]], SECOND - 0.05),
    ]
}

fn clad(s: &mut Scene, f: Face, u: [f32; 2], [low, high]: [f32; 2], gaps: &[Gap]) {
    brickwork(s, BLUE, f, u, [low, high], THICK - 0.03, gaps);
    let mut y = low + 0.12;
    while y < high - 0.03 {
        let mut from = u[0];
        let mut sorted: Vec<&Gap> = gaps.iter().filter(|g| y < g.top() + 0.02).collect();
        sorted.sort_by(|a, b| a.u.total_cmp(&b.u));
        for g in sorted {
            if g.u - g.half > from + 0.02 {
                panel(s, BLUE_LINE, f, [from, g.u - g.half], [y - 0.009, y + 0.009], 0.004);
            }
            from = g.u + g.half;
        }
        panel(s, BLUE_LINE, f, [from, u[1]], [y - 0.009, y + 0.009], 0.004);
        y += 0.12;
    }
}

/// A window with a white frame and four panes, with red shutters if there is room for them.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], shutters: bool) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.11, u + half + 0.11],
        [low - 0.05, high + 0.13],
        [0.0, 0.035],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.15, u + half + 0.15],
        [high + 0.13, high + 0.18],
        [0.0, 0.08],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.14, u + half + 0.14],
        [low - 0.1, low - 0.05],
        [0.0, 0.08],
    );
    let middle = (low + high) / 2.0;
    for y in [[low + 0.05, middle - 0.025], [middle + 0.025, high - 0.04]] {
        for x in [[u - half + 0.05, u - 0.014], [u + 0.014, u + half - 0.05]] {
            slab(s, PANES, f, x, y, [0.0, 0.043]);
        }
    }
    if !shutters {
        return;
    }
    for x in [u - half - 0.33, u + half + 0.33] {
        slab(s, RED, f, [x - 0.2, x + 0.2], [low - 0.02, high + 0.08], [0.0, 0.05]);
        let count = ((high - low) / 0.1) as usize;
        for i in 1..count {
            let y = low + 0.03 + 0.1 * i as f32;
            if (y - middle).abs() > 0.07 {
                slab(
                    s,
                    RED_DARK,
                    f,
                    [x - 0.15, x + 0.15],
                    [y - 0.015, y + 0.015],
                    [0.0, 0.055],
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    walls(s);
    roofs(s);
    porch(s);
    behind(s);
    stairs(s);
    garden(s);
}

fn walls(s: &mut Scene) {
    let base = FLOOR - 0.35;
    let front = Gap::new(DOOR, HALF, [STOOP - 0.06, FLOOR + HIGH], 0.0);
    clad(s, SITE.facing(0.0), [0.0, WIDE], [base, EAVE - 0.1], &[front]);
    clad(s, SITE.left(0.0), [-MAIN, 0.0], [base, EAVE - 0.1], &[]);
    let upper = Gap::new(UPPER_DOOR, 0.5, [SECOND - 0.1, SECOND + 2.1], 0.0);
    clad(s, SITE.right(WIDE), [0.0, MAIN], [base, EAVE - 0.1], &[upper]);
    let (from, to, high) = rooms::CLOSET_DOOR;
    let closet = Gap::new(
        -(from + to) / 2.0,
        (to - from) / 2.0 + 0.015,
        [SECOND - 0.01, SECOND + high + 0.015],
        0.0,
    );
    clad(s, SITE.behind(MAIN), [-WIDE, 0.0], [LOW_EAVE, EAVE - 0.1], &[closet]);
    clad(s, SITE.left(0.0), [-REAR, -MAIN], [base, LOW_EAVE], &[]);
    clad(s, SITE.right(WIDE), [MAIN, REAR], [base, LOW_EAVE], &[]);
    clad(s, SITE.behind(REAR), [-SUNROOM[0], 0.0], [base, LOW_EAVE], &[]);
    slab(
        s,
        BLUE,
        SITE.behind(REAR),
        [-SUNROOM[2], -SUNROOM[0]],
        [31.7, LOW_EAVE],
        [-0.05, 0.0],
    );
    clad(s, SITE.behind(REAR), [-WIDE, -SUNROOM[2]], [base, LOW_EAVE], &[]);
    // Blocks at the foot, and white boards at the corners and under the eaves.
    for (f, u) in [
        (SITE.facing(0.0), [0.0, WIDE]),
        (SITE.left(0.0), [-REAR, 0.0]),
        (SITE.right(WIDE), [0.0, REAR]),
        (SITE.behind(REAR), [-WIDE, 0.0]),
    ] {
        slab(s, C(0xa39a8c), f, u, [FOOT - 0.4, base], [-0.12, -0.02]);
        slab(s, WHITE, f, u, [base - 0.02, base + 0.1], [0.0, 0.03]);
    }
    for (f, u, high) in [
        (SITE.facing(0.0), [0.0, WIDE], EAVE),
        (SITE.left(0.0), [-MAIN, 0.0], EAVE),
        (SITE.right(WIDE), [0.0, MAIN], EAVE),
        (SITE.behind(MAIN), [-WIDE, 0.0], EAVE),
        (SITE.left(0.0), [-REAR, -MAIN], LOW_EAVE),
        (SITE.right(WIDE), [MAIN, REAR], LOW_EAVE),
    ] {
        slab(s, WHITE, f, u, [high - 0.55, high - 0.05], [0.0, 0.04]);
        slab(s, WHITE, f, u, [high - 0.16, high - 0.05], [0.04, 0.2]);
        let low = if high == EAVE && f.out.dot(SITE.behind(0.0).out) < 0.9 {
            base + 0.1
        } else {
            LOW_EAVE.min(high - 0.6)
        };
        for x in [u[0] + 0.09, u[1] - 0.09] {
            slab(
                s,
                WHITE,
                f,
                [x - 0.09, x + 0.09],
                [low.min(high - 0.6), high - 0.55],
                [0.0, 0.034],
            );
        }
    }
    slab(
        s,
        WHITE,
        SITE.behind(REAR),
        [-SUNROOM[0] + 0.05, 0.0],
        [LOW_EAVE - 0.55, LOW_EAVE - 0.05],
        [0.0, 0.04],
    );
    for (wing, at, half, low, high) in WINDOWS {
        let place = match wing {
            Front => 0.0,
            East => 0.0,
            West => WIDE,
            Back if low > CEILING => MAIN,
            Back => REAR,
        };
        let (f, way) = wall_of(wing, place);
        window(
            s,
            f,
            at * way,
            half,
            [low, high],
            wing == Front && at > 3.0 || wing == Back && low < CEILING,
        );
    }
    // The pair of windows at the front has one shutter between them.
    let f = SITE.facing(0.0);
    for y in [[FLOOR + 0.06, FLOOR + 2.6], [SECOND + 0.73, SECOND + 2.6]] {
        for u in [0.84, 2.275, 3.71] {
            slab(s, RED, f, [u - 0.18, u + 0.18], y, [0.0, 0.05]);
            for i in 1..((y[1] - y[0]) / 0.1) as usize {
                let v = y[0] + 0.1 * i as f32;
                slab(
                    s,
                    RED_DARK,
                    f,
                    [u - 0.13, u + 0.13],
                    [v - 0.015, v + 0.015],
                    [0.0, 0.055],
                );
            }
        }
    }
    // Round the front door, with a lamp on each side.
    for x in [DOOR - HALF - 0.07, DOOR + HALF + 0.07] {
        slab(s, WHITE, f, [x - 0.07, x + 0.07], [STOOP, FLOOR + HIGH], [0.0, 0.04]);
    }
    slab(
        s,
        WHITE,
        f,
        [DOOR - HALF - 0.14, DOOR + HALF + 0.14],
        [FLOOR + HIGH, FLOOR + HIGH + 0.5],
        [0.0, 0.04],
    );
    slab(
        s,
        PANES,
        f,
        [DOOR - HALF + 0.06, DOOR + HALF - 0.06],
        [FLOOR + HIGH + 0.07, FLOOR + HIGH + 0.38],
        [0.0, 0.048],
    );
    for x in [DOOR - 0.95, DOOR + 0.95] {
        slab(
            s,
            DARK,
            f,
            [x - 0.05, x + 0.05],
            [FLOOR + 1.55, FLOOR + 2.05],
            [0.0, 0.05],
        );
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [x - 0.06, x + 0.06],
            [FLOOR + 1.62, FLOOR + 1.9],
            [0.06, 0.17],
        );
        slab(
            s,
            DARK,
            f,
            [x - 0.08, x + 0.08],
            [FLOOR + 1.9, FLOOR + 1.94],
            [0.04, 0.19],
        );
    }
    s.letters(
        Mat::Charcoal,
        "910",
        f.p(DOOR + 0.95, FLOOR + 2.2, 0.03),
        f.right,
        f.out,
        0.018,
    );
    slab(
        s,
        DARK,
        f,
        [DOOR + 0.8, DOOR + 1.1],
        [FLOOR + 1.05, FLOOR + 1.35],
        [0.0, 0.1],
    );
    // The small coloured window of the bath.
    let (v, half, y) = STAINED;
    let f = SITE.left(0.0);
    slab(
        s,
        WHITE,
        f,
        [-v - half - 0.07, -v + half + 0.07],
        [y[0] - 0.07, y[1] + 0.07],
        [0.0, 0.035],
    );
    slab(s, C(0x7f9a8e), f, [-v - half, -v + half], y, [0.0, 0.043]);
    // White pipes from the gutters.
    for (f, u, high) in [
        (SITE.left(0.0), -MAIN + 0.3, EAVE),
        (SITE.right(WIDE), MAIN + 0.35, LOW_EAVE),
        (SITE.behind(REAR), -SUNROOM[0] + 0.12, 31.7),
    ] {
        slab(s, WHITE, f, [u - 0.045, u + 0.045], [27.0, high - 0.2], [0.041, 0.12]);
    }
}

fn roofs(s: &mut Scene) {
    let ink = [ROOF, SHADE];
    let (a, b, c, d) = (-OVER, WIDE + OVER, -OVER, MAIN + OVER);
    let ridge = [[4.1, RIDGE, 3.2], [4.1, RIDGE, 6.0]];
    let edge = [[a, EAVE, c], [b, EAVE, c], [b, EAVE, d], [a, EAVE, d]];
    SITE.slope(s, ink, &[edge[0], edge[1], ridge[0]]);
    SITE.slope(s, ink, &[edge[1], edge[2], ridge[1], ridge[0]]);
    SITE.slope(s, ink, &[edge[2], edge[3], ridge[1]]);
    SITE.slope(s, ink, &[edge[3], edge[0], ridge[0], ridge[1]]);
    // The gable at the front, clad in shingles, with a small louvre.
    let (middle, half, top) = (2.65, 3.1, 38.65);
    let far = 3.2 - (RIDGE - top) * (3.2 + OVER) / (RIDGE - EAVE);
    for way in [-1.0, 1.0] {
        let end = middle + way * half;
        SITE.slope(
            s,
            ink,
            &[
                [middle, top, c - 0.02],
                [middle, top, far + 0.05],
                [end, EAVE + 0.01, c - 0.02],
            ],
        );
        let f = SITE.facing(0.0);
        bar(
            s,
            WHITE,
            f,
            [middle, top - 0.16],
            [end, EAVE - 0.12],
            0.24,
            [0.34, OVER],
        );
        bar(
            s,
            SHADE,
            f,
            [middle, top - 0.36],
            [end - way * 0.35, EAVE - 0.12],
            0.14,
            [0.0, 0.06],
        );
    }
    let f = SITE.facing(0.0);
    let slope = (top - EAVE) / half;
    prism(
        s,
        C(0x85abc8),
        f,
        &[
            [middle - half + 0.2, EAVE - 0.1],
            [middle + half - 0.2, EAVE - 0.1],
            [middle, top - 0.2],
        ],
        [-0.1, 0.0],
    );
    for i in 0..13 {
        let y = EAVE + 0.02 + 0.14 * i as f32;
        let w = (top - 0.45 - y) / slope;
        if w > 0.1 {
            slab(
                s,
                BLUE_LINE,
                f,
                [middle - w, middle + w],
                [y - 0.008, y + 0.008],
                [0.0, 0.006],
            );
            for j in 0..((2.0 * w) / 0.2) as usize {
                let u = middle - w + 0.1 + 0.2 * j as f32 + if i % 2 == 0 { 0.0 } else { 0.1 };
                if u < middle + w {
                    slab(
                        s,
                        BLUE_LINE,
                        f,
                        [u - 0.006, u + 0.006],
                        [y + 0.008, y + 0.132],
                        [0.0, 0.006],
                    );
                }
            }
        }
    }
    let louvre = |r: f32, y: f32| {
        vec![
            [middle - r, y],
            [middle + r, y],
            [middle + r, 37.62],
            [middle, 37.62 + r * 1.1],
            [middle - r, 37.62],
        ]
    };
    prism(s, WHITE, f, &louvre(0.24, 37.1), [0.0, 0.05]);
    prism(s, SHADE, f, &louvre(0.17, 37.17), [0.0, 0.056]);
    for i in 0..5 {
        let y = 37.24 + 0.09 * i as f32;
        slab(
            s,
            C(0x8d9094),
            f,
            [middle - 0.15, middle + 0.15],
            [y - 0.015, y + 0.015],
            [0.0, 0.066],
        );
    }
    // White eaves, all round.
    for (u, v) in [
        ([a, b], [c, c + 0.06]),
        ([a, b], [d - 0.06, d]),
        ([a, a + 0.06], [c, d]),
        ([b - 0.06, b], [c, d]),
    ] {
        SITE.cuboid(s, WHITE, u, [EAVE - 0.18, EAVE - 0.055], v);
    }
    // The low part behind.
    let (a, b, c, d) = (-0.3, WIDE + 0.3, MAIN + 0.01, REAR + 0.35);
    let ridge = [[4.2, LOW_RIDGE, c], [4.2, LOW_RIDGE, 12.9]];
    let edge = [[a, LOW_EAVE, c], [b, LOW_EAVE, c], [b, LOW_EAVE, d], [a, LOW_EAVE, d]];
    SITE.slope(s, ink, &[edge[1], edge[2], ridge[1], ridge[0]]);
    SITE.slope(s, ink, &[edge[2], edge[3], ridge[1]]);
    SITE.slope(s, ink, &[edge[3], edge[0], ridge[0], ridge[1]]);
    for (u, v) in [
        ([a, b], [d - 0.06, d]),
        ([a, a + 0.06], [c + 0.5, d - 0.06]),
        ([b - 0.06, b], [c + 0.5, d - 0.06]),
    ] {
        SITE.cuboid(s, WHITE, u, [LOW_EAVE - 0.18, LOW_EAVE - 0.055], v);
    }
    for [u, v] in [[0.35, 2.35], [0.35, 7.65]] {
        SITE.chimney(s, C(0x8f4a3a), [u, v], [0.24, 0.5], [TOP + 0.12, 39.4]);
    }
    SITE.chimney(s, C(0x8f4a3a), [4.45, 14.15], [0.27, 0.27], [CEILING + 0.12, 36.75]);
}

fn porch(s: &mut Scene) {
    for u in POSTS {
        // Turned posts between square ends.
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.07, u + 0.07],
            [STOOP, STOOP + 1.0],
            [FRONT - 0.07, FRONT + 0.07],
        );
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.07, u + 0.07],
            [STOOP + 2.1, BEAM[0]],
            [FRONT - 0.07, FRONT + 0.07],
        );
        let p = SITE.at(u, FRONT);
        let y = STOOP + 1.0;
        lathe(
            s,
            WHITE,
            [p.x, p.y],
            &[
                (y, 0.05),
                (y + 0.08, 0.075),
                (y + 0.16, 0.04),
                (y + 0.55, 0.068),
                (y + 0.94, 0.04),
                (y + 1.02, 0.075),
                (y + 1.1, 0.05),
            ],
            10,
            0.0,
        );
    }
    // Rails of small squares.
    for [a, b] in RAILS {
        let (f, half) = SITE.between(a, b);
        for y in [0.12, 0.4, 0.62, 0.86] {
            slab(
                s,
                WHITE,
                f,
                [-half, half],
                [STOOP + y - 0.025, STOOP + y + 0.025],
                [-0.03, 0.03],
            );
        }
        let count = (half * 2.0 / 0.24).round() as usize;
        for i in 1..count {
            let u = -half + 2.0 * half * i as f32 / count as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.02, u + 0.02],
                [STOOP + 0.12, STOOP + 0.86],
                [-0.024, 0.024],
            );
        }
    }
    // The beam, and the fringe under it: a board with a wavy edge, a row of small points and a rail.
    let ends = [
        [[0.12, FRONT], [WIDE - 0.12, FRONT]],
        [[0.12, FRONT], [0.12, 0.0]],
        [[WIDE - 0.12, FRONT], [WIDE - 0.12, 0.0]],
    ];
    for [a, b] in ends {
        let (f, half) = SITE.between(a, b);
        slab(s, WHITE, f, [-half, half], BEAM, [-0.09, 0.09]);
        slab(
            s,
            WHITE,
            f,
            [-half, half],
            [BEAM[0] - 0.34, BEAM[0] - 0.3],
            [-0.03, 0.03],
        );
        let count = (half * 2.0 / 0.36).round() as usize;
        for i in 0..count {
            let u = -half + 2.0 * half * (i as f32 + 0.5) / count as f32;
            prism(
                s,
                WHITE,
                f,
                &[
                    [u - 0.18, BEAM[0] - 0.02],
                    [u + 0.18, BEAM[0] - 0.02],
                    [u + 0.18, BEAM[0] - 0.07],
                    [u + 0.06, BEAM[0] - 0.17],
                    [u - 0.06, BEAM[0] - 0.17],
                    [u - 0.18, BEAM[0] - 0.07],
                ],
                [-0.02, 0.02],
            );
            for k in [-0.12, 0.0, 0.12] {
                prism(
                    s,
                    WHITE,
                    f,
                    &[
                        [u + k - 0.045, BEAM[0] - 0.34],
                        [u + k + 0.045, BEAM[0] - 0.34],
                        [u + k + 0.045, BEAM[0] - 0.42],
                        [u + k, BEAM[0] - 0.49],
                        [u + k - 0.045, BEAM[0] - 0.42],
                    ],
                    [-0.018, 0.018],
                );
                slab(
                    s,
                    WHITE,
                    f,
                    [u + k - 0.013, u + k + 0.013],
                    [BEAM[0] - 0.3, BEAM[0] - 0.16],
                    [-0.014, 0.014],
                );
            }
        }
    }
    SITE.level(
        s,
        WHITE,
        &[[0.0, FRONT], [WIDE, FRONT], [WIDE, -0.01], [0.0, -0.01]],
        BEAM[1] - 0.02,
        false,
    );
    let ink = [ROOF, SHADE];
    let (a, b, c) = (-0.35, WIDE + 0.35, -2.0);
    let (low, high) = (32.16, 32.95);
    SITE.slope(
        s,
        ink,
        &[
            [a, low, c],
            [b, low, c],
            [b - 0.35, high, -0.01],
            [a + 0.35, high, -0.01],
        ],
    );
    SITE.slope(s, ink, &[[a, low, c], [a, low, -0.01], [a + 0.35, high, -0.01]]);
    SITE.slope(s, ink, &[[b, low, c], [b, low, -0.01], [b - 0.35, high, -0.01]]);
    SITE.cuboid(s, WHITE, [a, b], [low - 0.14, low - 0.055], [c, c + 0.05]);
    for u in [[a, a + 0.05], [b - 0.05, b]] {
        SITE.cuboid(s, WHITE, u, [low - 0.14, low - 0.055], [c + 0.05, 0.0]);
    }
    // The small gable over the steps.
    let (middle, half, top) = (6.45, 1.5, 33.35);
    for way in [-1.0, 1.0] {
        SITE.slope(
            s,
            ink,
            &[
                [middle, top, c - 0.05],
                [middle, top, -0.01],
                [middle + way * half, low + 0.02, c - 0.05],
            ],
        );
        bar(
            s,
            WHITE,
            SITE.facing(c),
            [middle, top - 0.13],
            [middle + way * (half - 0.05), low - 0.06],
            0.17,
            [-0.04, 0.03],
        );
    }
    prism(
        s,
        BLUE,
        SITE.facing(c + 0.12),
        &[
            [middle - half + 0.15, low],
            [middle + half - 0.15, low],
            [middle, top - 0.1],
        ],
        [-0.04, 0.0],
    );
    for at in URNS {
        house::urn(s, C(0xb9ad97), SITE.p3(at[0], STOOP, at[1]), 0.6);
    }
}

/// Strips crossed over a dark ground.
fn lattice(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(s, C(0x3d4a52), f, [a, b], [low, high], [-0.06, -0.03]);
    let tall = high - low;
    let mut at = a - tall;
    while at < b {
        // Each strip is cut where it leaves the panel.
        let (from, to) = (at.max(a), (at + tall).min(b));
        if to - from > 0.08 {
            bar(
                s,
                C(0x86aec9),
                f,
                [from, low + from - at],
                [to, low + to - at],
                0.04,
                [-0.03, -0.015],
            );
            bar(
                s,
                C(0x92b8d2),
                f,
                [from, high - (from - at)],
                [to, high - (to - at)],
                0.04,
                [-0.015, 0.0],
            );
        }
        at += 0.17;
    }
    for x in [a, b] {
        slab(s, BLUE, f, [x - 0.04, x + 0.04], [low, high], [-0.05, 0.03]);
    }
}

/// The faces of the sunroom to the west, south and east, and the stretch of each.
fn sunroom_faces() -> [(Face, [f32; 2]); 3] {
    let [u0, v0, u1, v1] = SUNROOM;
    [
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -u0]),
        (SITE.left(u0), [-v1, -v0]),
    ]
}

fn behind(s: &mut Scene) {
    let floor = FLOOR - 0.3;
    let door = Gap::new(-DECK_DOOR, 0.5, [FLOOR - 0.1, FLOOR + 2.08], 0.0);
    for (i, (f, u)) in sunroom_faces().into_iter().enumerate() {
        clad(
            s,
            f,
            u,
            [floor, 31.72],
            if i == 2 { std::slice::from_ref(&door) } else { &[] },
        );
        for x in [u[0] + 0.06, u[1] - 0.06] {
            slab(s, BLUE, f, [x - 0.06, x + 0.06], [floor, 31.72], [0.0, 0.03]);
        }
        slab(s, BLUE, f, u, [floor - 0.1, floor + 0.08], [0.0, 0.035]);
        let count = 3;
        for k in 0..count {
            let at = |k: usize| u[0] + (u[1] - u[0]) * k as f32 / count as f32;
            lattice(s, f, [at(k), at(k + 1)], [FOOT, floor - 0.1]);
        }
    }
    for (f, x) in sunroom_windows() {
        pane_pair(s, WHITE, f, x, [0.0, 0.0]);
    }
    // The frame of the door to the deck.
    let f = SITE.left(SUNROOM[0]);
    for x in [-DECK_DOOR - 0.56, -DECK_DOOR + 0.56] {
        slab(
            s,
            WHITE,
            f,
            [x - 0.06, x + 0.06],
            [FLOOR - 0.045, FLOOR + 2.08],
            [0.0, 0.035],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [-DECK_DOOR - 0.62, -DECK_DOOR + 0.62],
        [FLOOR + 2.08, FLOOR + 2.2],
        [0.0, 0.035],
    );
    // The roof leans to the south, on rafters that can be seen.
    let [u0, v0, u1, v1] = SUNROOM;
    let (high, low) = (32.05, 31.8);
    SITE.slope(
        s,
        [C(0xdedcd2), BLUE],
        &[
            [u0 - 0.4, high, v0 + 0.36],
            [u1 + 0.3, high, v0 + 0.36],
            [u1 + 0.3, low, v1 + 0.45],
            [u0 - 0.4, low, v1 + 0.45],
        ],
    );
    SITE.cuboid(
        s,
        WHITE,
        [u0 - 0.4, u1 + 0.3],
        [low - 0.17, low - 0.055],
        [v1 + 0.39, v1 + 0.5],
    );
    for i in 0..9 {
        let u = u0 + 0.1 + 0.45 * i as f32;
        SITE.cuboid(
            s,
            BLUE,
            [u - 0.025, u + 0.025],
            [low - 0.16, low - 0.05],
            [v1 + 0.01, v1 + 0.38],
        );
    }
    // The box of an air conditioner in the window to the south.
    let f = SITE.behind(v1);
    slab(
        s,
        C(0xe6e6e2),
        f,
        [-6.35, -5.75],
        [FLOOR + 0.72, FLOOR + 1.1],
        [0.04, 0.42],
    );
    slab(
        s,
        C(0xb3b5b4),
        f,
        [-6.3, -5.8],
        [FLOOR + 0.77, FLOOR + 1.05],
        [0.42, 0.426],
    );
    // The striped awning over the door to the deck.
    let f = SITE.left(SUNROOM[0]);
    let count = 14;
    for i in 0..count {
        let at = |i: usize| -DECK_DOOR - 0.8 + 1.6 * i as f32 / count as f32;
        let ink = if i % 2 == 0 { WHITE } else { SHADE };
        let corners = [
            f.p(at(i), 31.72, 0.02),
            f.p(at(i + 1), 31.72, 0.02),
            f.p(at(i + 1), 31.42, 1.1),
            f.p(at(i), 31.42, 1.1),
        ];
        sheet3(s, ink, &corners, corners[0] + Vec3::Y * 900.0);
        sheet3(
            s,
            SHADE,
            &corners.map(|p| p - Vec3::Y * 0.02),
            corners[0] - Vec3::Y * 900.0,
        );
        slab(s, ink, f, [at(i), at(i + 1)], [31.3, 31.42], [1.08, 1.1]);
    }
    // The rails of the deck: white pickets between posts with dark caps.
    for [a, b] in DECK_RAILS {
        let (f, half) = SITE.between(a, b);
        let y = FLOOR - 0.05;
        for (low, high, d) in [(0.08, 0.13, 0.025), (0.88, 0.94, 0.04)] {
            slab(s, WHITE, f, [-half, half], [y + low, y + high], [-d, d]);
        }
        for i in 1..(half * 2.0 / 0.13) as usize {
            let u = -half + 0.13 * i as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.018, u + 0.018],
                [y + 0.13, y + 0.88],
                [-0.018, 0.018],
            );
        }
        for u in [-half, half] {
            slab(s, WHITE, f, [u - 0.05, u + 0.05], [y, y + 1.05], [-0.05, 0.05]);
            slab(s, DARK, f, [u - 0.06, u + 0.06], [y + 1.05, y + 1.1], [-0.06, 0.06]);
        }
    }
    let p = SITE.at(MACHINE[0], MACHINE[1]);
    yard::cooler(s, p, map::ground(p), Vec2::X);
}

/// The pairs of windows of the sunroom: the wall and the middle along it.
pub fn sunroom_windows() -> [(Face, f32); 4] {
    let [_, _, u1, v1] = SUNROOM;
    [
        (SITE.behind(v1), -4.85),
        (SITE.behind(v1), -6.7),
        (SITE.right(u1), 18.1),
        (SITE.right(u1), 19.75),
    ]
}

/// Two sash windows side by side, with six panes over one. `more` moves them up and out.
pub fn pane_pair(s: &mut Scene, frame: Ink, f: Face, u: f32, [d, _]: [f32; 2]) {
    let (low, high) = (FLOOR + 0.7, FLOOR + 2.15);
    slab(
        s,
        frame,
        f,
        [u - 0.78, u + 0.78],
        [low - 0.08, high + 0.08],
        [d, d + 0.035],
    );
    let middle = (low + high) / 2.0;
    for x in [u - 0.37, u + 0.37] {
        slab(s, PANES, f, [x - 0.32, x + 0.32], [low, middle - 0.02], [d, d + 0.043]);
        for i in 0..3 {
            for j in 0..2 {
                let (a, y) = (x - 0.32 + 0.2167 * i as f32, middle + 0.02 + 0.35 * j as f32);
                slab(s, PANES, f, [a, a + 0.2], [y, y + 0.335], [d, d + 0.043]);
            }
        }
    }
}

fn stairs(s: &mut Scene) {
    let y0 = |([a, b], y): ([[f32; 2]; 2], f32)| (SITE.between(a, b), y);
    for ((f, half), y) in landing_rails().map(y0) {
        for h in [0.45, 0.92] {
            slab(s, DARK, f, [-half, half], [y + h - 0.02, y + h + 0.02], [-0.02, 0.02]);
        }
        for i in 0..=(half * 2.0 / 0.16) as usize {
            let u = -half + 0.16 * i as f32;
            slab(s, DARK, f, [u - 0.009, u + 0.009], [y, y + 0.9], [-0.009, 0.009]);
        }
    }
    // A small red roof over the upper landing.
    let [_, _, _, d, e] = SIDE_STAIR;
    let (a, b) = (WIDE + 0.01, SIDE[1] + 0.2);
    SITE.slope(
        s,
        [ROOF, SHADE],
        &[
            [a, SECOND + 2.75, e - 0.1],
            [a, SECOND + 2.75, d + 0.1],
            [b, SECOND + 2.4, d + 0.1],
            [b, SECOND + 2.4, e - 0.1],
        ],
    );
    for v in [e + 0.05, d - 0.05] {
        let u = SIDE[1] - 0.05;
        SITE.cuboid(
            s,
            DARK,
            [u - 0.03, u + 0.03],
            [SECOND - 0.05, SECOND + 2.38],
            [v - 0.03, v + 0.03],
        );
    }
    let f = SITE.right(WIDE);
    for x in [UPPER_DOOR - 0.56, UPPER_DOOR + 0.56] {
        slab(
            s,
            WHITE,
            f,
            [x - 0.06, x + 0.06],
            [SECOND - 0.045, SECOND + 2.1],
            [0.0, 0.035],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [UPPER_DOOR - 0.62, UPPER_DOOR + 0.62],
        [SECOND + 2.1, SECOND + 2.25],
        [0.0, 0.035],
    );
}

fn garden(s: &mut Scene) {
    for ends in WALLS {
        let ends = line(&ends);
        yard::low_wall(s, &ends, 0.2, [0.5, BLOCKS], Mat::Trim);
        yard::low_wall(s, &ends, 0.27, [-BLOCKS, BLOCKS + 0.07], Mat::RedBrick);
    }
    outdoors::fence(s, &line(&IRON), 1.3, (0.13, 0.014), Mat::Charcoal);
    for ([u, v], size) in HEDGE {
        outdoors::shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
    // The dish on its post, without its lettering.
    let p = SITE.at(DISH[0], DISH[1]);
    s.mat(Mat::Steel)
        .block(up(p, 0.65), Vec3::X, Vec3::new(0.05, 1.4, 0.05));
    let f = Face::new(up(p, 1.45), Vec3::new(0.5, 0.0, 0.87));
    disc(s, C(0xd9dbda), f, [0.0, 0.0], 0.36, 0.06);
    ring(s, C(0xb4b7b8), f, [0.0, 0.0], 0.34, 0.38, [0.03, 0.075]);
    bar(s, DARK, f, [0.0, -0.3], [0.0, 0.0], 0.03, [0.08, 0.35]);
    // Two iron lids in the path.
    let [round, square] = LIDS.map(|[u, v]| SITE.at(u, v));
    lathe(
        s,
        C(0x5b4038),
        [round.x, round.y],
        &[
            (map::ground(round), 0.21),
            (map::ground(round) + 0.03, 0.21),
            (map::ground(round) + 0.031, 0.001),
        ],
        14,
        0.0,
    );
    s.tinted(0x5b4038, |b| {
        b.block(up(square, 0.01), Vec3::X, Vec3::new(0.42, 0.045, 0.28))
    });
    // A ring of loose bricks in the yard.
    let middle = SITE.at(2.6, 25.5);
    for i in 0..18 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 18.0);
        let q = middle + way * Vec2::new(0.95, 0.8);
        s.mat(Mat::RedBrick)
            .block(up(q, 0.04), Vec3::new(-way.y, 0.0, way.x), Vec3::new(0.22, 0.11, 0.1));
    }
}
