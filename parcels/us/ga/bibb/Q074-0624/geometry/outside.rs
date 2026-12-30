//! The brick, the porch, the roofs and the yard.

use super::*;
use crate::city::world::{
    house::balusters,
    kit::Model,
    outdoors::{self, up},
    yard,
};

/// The stone posts of the porch.
const POSTS: [[f32; 2]; 6] = [
    [-3.65, -3.15],
    [-0.2, -3.15],
    [5.05, -3.15],
    [WIDE - 0.3, -3.15],
    [-3.65, 1.85],
    [-3.05, 6.1],
];
const POST: f32 = 0.27;
/// The rails between them.
const RAILS: [[[f32; 2]; 2]; 7] = [
    [[-3.38, -3.15], [-0.47, -3.15]],
    [[0.07, -3.15], [4.78, -3.15]],
    [[WIDE - 0.3, -2.88], [WIDE - 0.3, -0.02]],
    [[-3.65, -2.88], [-3.65, 1.58]],
    [[-3.38, 1.98], [-3.05, 1.98]],
    [[-3.05, 1.98], [-3.05, 5.83]],
    [[-2.78, 6.1], [-0.02, 6.1]],
];

const BEAM: [f32; 2] = [31.35, 31.88];
/// The steps, from one stone cheek to the other.
const STEPS: [f32; 2] = [5.6, 9.8];
const STEP_FOOT: f32 = -4.62;

const METER: [f32; 2] = [3.9, -3.85];
const FLOOD: [f32; 2] = [3.0, -11.2];
/// The meter for power on the eastern wall, by its `v`.
const POWER: f32 = 12.8;
/// The crape myrtle west of the walk, and round shrubs: place and size.
const MYRTLE: [f32; 2] = [11.9, -6.0];
const SHRUBS: [([f32; 2], f32); 3] = [([-4.2, -4.9], 0.95), ([11.9, -4.4], 0.7), ([WIDE + 0.9, -2.0], 0.6)];

pub fn build(m: &mut Model) {
    for plan in [PORCH_FRONT, PORCH_CORNER, PORCH_SIDE] {
        m.floor(SITE.plan(plan), STOOP, 2.4, Mat::PaintGrey, Mat::Stone);
    }
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    let foot = SITE.at(middle, STEP_FOOT);
    outdoors::steps(
        m,
        foot,
        SITE.at(middle, PORCH_FRONT[1]),
        STEPS[1] - STEPS[0],
        [map::ground(foot), STOOP],
        Mat::Concrete,
    );
    // The stone cheeks beside them.
    for u in [[STEPS[0] - 0.5, STEPS[0] - 0.02], [STEPS[1] + 0.02, STEPS[1] + 0.5]] {
        m.solid(
            Mat::Stone,
            SITE.plan([u[0], STEP_FOOT, u[1], PORCH_FRONT[1] - 0.005]),
            FOOT,
            STOOP - 0.08,
        );
    }
    m.light(SITE.at(DOOR - 0.5, -1.7), STOOP + 2.6, 9_000.0, 5.0);
    m.light(SITE.at(-1.9, 1.5), STOOP + 2.6, 9_000.0, 5.0);
    // The landing at the back and its stair, closed with boards underneath.
    let [u0, v0, u1, v1] = BACK_STAIR;
    let middle = (v0 + v1) / 2.0;
    m.floor(
        SITE.plan([u0, v0, LANDING_END, v1]),
        BACK_STOOP,
        0.2,
        Mat::PaintGrey,
        Mat::Cream,
    );
    m.solid(
        Mat::Cream,
        SITE.plan([u0 + 0.04, v0 + 0.01, LANDING_END, v1 - 0.04]),
        FOOT - 0.4,
        BACK_STOOP - 0.2,
    );
    let foot = SITE.at(u1, middle);
    let low = map::ground(foot);
    outdoors::steps(
        m,
        foot,
        SITE.at(LANDING_END, middle),
        v1 - v0 - 0.04,
        [low, BACK_STOOP],
        Mat::PaintGrey,
    );
    let parts = 12;
    for i in 0..parts {
        let at = |i: usize| i as f32 / parts as f32;
        let top = low + (BACK_STOOP - low) * at(i) - 0.1;
        if top > low + 0.05 {
            m.solid(
                Mat::Cream,
                SITE.plan([
                    u1 + (LANDING_END - u1) * at(i + 1),
                    v0 + 0.02,
                    u1 + (LANDING_END - u1) * at(i),
                    v1 - 0.06,
                ]),
                low - 0.6,
                top,
            );
        }
    }
    outdoors::handrail(
        m,
        SITE.at(u1 - 0.05, v1 - 0.06),
        SITE.at(LANDING_END + 0.1, v1 - 0.06),
        [low, BACK_STOOP],
        Mat::Trim,
    );
    for u in [u0 + 0.08, LANDING_END - 0.02] {
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.075, v1 - 0.155, u + 0.075, v1 - 0.005]),
            BACK_STOOP,
            31.4,
        );
    }
    m.light(SITE.at(BACK_DOOR, middle), BACK_STOOP + 2.4, 6_000.0, 4.0);
}

/// The rails round the landing at the back.
const BACK_RAILS: [[[f32; 2]; 2]; 2] = [
    [
        [BACK_STAIR[0] + 0.08, REAR + 0.02],
        [BACK_STAIR[0] + 0.08, BACK_STAIR[3] - 0.16],
    ],
    [
        [BACK_STAIR[0] + 0.16, BACK_STAIR[3] - 0.08],
        [LANDING_END - 0.1, BACK_STAIR[3] - 0.08],
    ],
];

/// The fence of steel mesh round the back yard, with its gates left open, and the wall of blocks along the western side.
fn fences() -> [Vec<Vec2>; 5] {
    [
        vec![[-0.05, REAR - 0.1], [-2.6, REAR - 0.1], [-2.6, DRIVE[1] - 0.1]],
        vec![[-2.6, DRIVE[3] + 0.1], [-2.6, 34.8], [BLOCKS, 34.8]],
        vec![[WIDE + 0.05, REAR - 0.1], [WIDE + 1.5, REAR - 0.1]],
        // The two leaves over the drive, turned out to the street.
        vec![[-2.7, DRIVE[1] - 0.1], [-3.9, DRIVE[1] - 0.35]],
        vec![[-2.7, DRIVE[3] + 0.1], [-3.9, DRIVE[3] + 0.35]],
    ]
    .map(|line| line.into_iter().map(|[u, v]: [f32; 2]| SITE.at(u, v)).collect())
}
const MESH: f32 = 1.5;
const BLOCKS: f32 = 13.6;
const BLOCK_WALLS: [[f32; 2]; 2] = [[13.2, 21.4], [23.0, 38.9]];
/// Two air conditioners between the house and that wall, by their `v`, as seen from the garden of 910 High Street.
const COOLERS: [f32; 2] = [13.7, 15.0];

fn block_wall([from, to]: [f32; 2]) -> [Vec2; 2] {
    [SITE.at(BLOCKS, from), SITE.at(BLOCKS, to)]
}

/// The wall of a side, and which way its own `u` runs.
pub fn wall_of(side: Side) -> (Face, f32) {
    match side {
        Front => (SITE.facing(0.0), 1.0),
        Back => (SITE.behind(REAR), -1.0),
        East => (SITE.left(0.0), -1.0),
        West => (SITE.right(WIDE), 1.0),
    }
}

/// A window with a cream frame and dark sashes, on a stone sill.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.1, u + half + 0.1],
        [low - 0.02, high + 0.1],
        [0.0, 0.04],
    );
    slab(
        s,
        GREYSTONE,
        f,
        [u - half - 0.2, u + half + 0.2],
        [low - 0.17, low - 0.02],
        [0.0, 0.09],
    );
    slab(s, SASH, f, [u - half, u + half], [low, high], [0.0, 0.05]);
    let middle = (low + high) / 2.0;
    for [a, b] in [[low + 0.06, middle - 0.025], [middle + 0.025, high - 0.05]] {
        for [c, d] in [[u - half + 0.05, u - 0.014], [u + 0.014, u + half - 0.05]] {
            slab(s, PANES, f, [c, d], [a, b], [0.0, 0.058]);
        }
    }
}

pub fn draw(s: &mut Scene) {
    walls(s);
    for (side, at, half, low, high) in WINDOWS {
        let (f, way) = wall_of(side);
        window(s, f, at * way, half, [low, high]);
        // The fans of pale stone on the western wall can be seen from the windows of 910 High Street.
        if high < CEILING {
            fan(s, f, at * way, half + 0.12, high + 0.11);
        }
    }
    front(s);
    bay(s);
    low_part(s);
    roofs(s);
    porch(s);
    yard_things(s);
}

/// The top of the wing's roof.
fn wing(u: f32) -> f32 {
    let middle = (NOTCH[0] + WIDE) / 2.0;
    slope(middle) - PITCH * (u - middle).abs()
}

fn walls(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let under = |u: f32| slope(u) - 0.14;
    let gap = Gap::new(DOOR, HALF, [STOOP - 0.06, FLOOR + HIGH], 0.0);
    brickwork(s, BRICK, f, [0.0, WIDE], [FOOT, under(0.0)], THICK, &[gap]);
    prism(
        s,
        BRICK,
        f,
        &[[0.0, under(0.0)], [WIDE, under(0.0)], [MIDDLE, under(MIDDLE)]],
        [-THICK, 0.0],
    );
    slab(
        s,
        BRICK,
        SITE.right(WIDE),
        [0.0, REAR],
        [FOOT, under(0.0)],
        [-THICK, 0.0],
    );
    let east = SITE.left(0.0);
    slab(s, BRICK, east, [-BAY[3][1], 0.0], [FOOT, under(0.0)], [-THICK, 0.0]);
    slab(
        s,
        BRICK,
        east,
        [-NOTCH[1] - 0.1, -BAY[0][1]],
        [FOOT, under(0.0)],
        [-THICK, 0.0],
    );
    slab(
        s,
        BRICK,
        east,
        [-BAY[0][1], -BAY[3][1]],
        [TOP + 0.1, under(0.0)],
        [-THICK, 0.0],
    );
    // The back of the main house over the low part, and its gable, with a louvre like half a wheel.
    let end = SITE.behind(NOTCH[1] + 0.1);
    slab(s, BRICK, end, [-NOTCH[0], 0.0], [32.0, under(0.0)], [-0.03, 0.0]);
    prism(
        s,
        BRICK,
        end,
        &[[-WIDE, under(0.0)], [0.0, under(0.0)], [-MIDDLE, under(MIDDLE)]],
        [-0.03, 0.0],
    );
    let louvre = |r: f32| circle(-4.75, 37.35, r, 0.0, std::f32::consts::PI, 12);
    prism(s, CREAM, end, &louvre(0.46), [0.0, 0.05]);
    prism(s, CREAM_SHADE, end, &louvre(0.36), [0.0, 0.058]);
    for i in 1..5 {
        let y = 0.07 * i as f32;
        let half = (0.36f32 * 0.36 - y * y).sqrt() - 0.02;
        slab(
            s,
            CREAM,
            end,
            [-4.75 - half, -4.75 + half],
            [37.35 + y - 0.018, 37.35 + y + 0.018],
            [0.0, 0.075],
        );
    }
    // The wing: its back with a gable, and its side over the low part.
    let back = SITE.behind(REAR);
    slab(s, BRICK, back, [-WIDE, -NOTCH[0]], [FOOT, under(0.0)], [-THICK, 0.0]);
    let peak = (NOTCH[0] + WIDE) / 2.0;
    prism(
        s,
        BRICK,
        back,
        &[[-WIDE, under(0.0)], [-NOTCH[0], under(0.0)], [-peak, wing(peak) - 0.14]],
        [-THICK, 0.0],
    );
    slab(
        s,
        BRICK,
        SITE.left(NOTCH[0]),
        [-REAR, -NOTCH[1] - 0.1],
        [32.0, under(0.0)],
        [-0.03, 0.0],
    );
    window(s, end, -UPPER_BACK, 0.45, UPPER);
    window(s, SITE.left(NOTCH[0]), -UPPER_WING, 0.42, UPPER);
    // Rough stone at the foot, with a smooth course over it.
    for (own, u) in [
        (SITE.right(WIDE), [0.0, REAR]),
        (back, [-WIDE, -NOTCH[0]]),
        (east, [-NOTCH[1] - 0.07, -BAY[0][1]]),
    ] {
        stone_foot(s, own, u);
    }
    slab(s, SASH, back, [-8.4, -7.5], [FLOOR - 0.75, FLOOR - 0.5], [0.0, 0.075]);
}

/// The stone at the foot of a wall: courses of rough blocks.
fn stone_foot(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, C(0xa08e78), f, u, [FOOT - 0.5, FLOOR - 0.42], [0.0, 0.05]);
    slab(s, BAND, f, u, [FLOOR - 0.42, FLOOR - 0.25], [0.0, 0.08]);
    for i in 0..9 {
        let y = FLOOR - 0.42 - 0.3 * (i + 1) as f32;
        slab(s, C(0x857560), f, u, [y - 0.012, y + 0.012], [0.0, 0.056]);
        let mut at = u[0] + 0.35 * (1 + i % 2) as f32;
        while at < u[1] - 0.1 {
            slab(
                s,
                C(0x857560),
                f,
                [at - 0.012, at + 0.012],
                [y + 0.012, y + 0.288],
                [0.0, 0.056],
            );
            at += 0.75;
        }
    }
}

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    // The pale band under the gable with a cream line on it.
    slab(s, BAND, f, [0.0, WIDE], [34.98, 35.2], [0.0, 0.05]);
    slab(s, CREAM, f, [0.0, WIDE], [35.2, 35.27], [0.0, 0.1]);
    // The round window, with a stone at each quarter.
    let c = [MIDDLE, 37.2];
    ring(s, CREAM, f, c, 0.42, 0.53, [0.0, 0.05]);
    disc(s, PANES, f, c, 0.43, 0.02);
    for i in 0..4 {
        let turn = i as f32 * std::f32::consts::FRAC_PI_4;
        let way = Vec2::from_angle(turn) * 0.42;
        bar(
            s,
            SASH,
            f,
            [c[0] - way.x, c[1] - way.y],
            [c[0] + way.x, c[1] + way.y],
            0.03,
            [0.0, 0.03 + 0.003 * i as f32],
        );
    }
    for (u, y) in [(0.0, 0.66), (0.0, -0.66), (0.66, 0.0), (-0.66, 0.0)] {
        slab(
            s,
            BAND,
            f,
            [c[0] + u - 0.12, c[0] + u + 0.12],
            [c[1] + y - 0.14, c[1] + y + 0.14],
            [0.0, 0.07],
        );
    }
    // The window of three parts: a wide one in the middle, and lights over it.
    let (u, half, [low, high]) = TRIPLE;
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.1, u + half + 0.1],
        [low - 0.02, high + 0.12],
        [0.0, 0.05],
    );
    slab(
        s,
        GREYSTONE,
        f,
        [u - half - 0.2, u + half + 0.2],
        [low - 0.2, low - 0.02],
        [0.0, 0.1],
    );
    let bar_at = high - 0.62;
    for (a, b, y) in [
        (-half, -0.68, [low, high]),
        (0.68, half, [low, high]),
        (-0.56, 0.56, [low, bar_at - 0.05]),
        (-0.56, 0.56, [bar_at + 0.05, high]),
    ] {
        slab(s, SASH, f, [u + a, u + b], y, [0.0, 0.06]);
        slab(
            s,
            PANES,
            f,
            [u + a + 0.05, u + b - 0.05],
            [y[0] + 0.06, y[1] - 0.05],
            [0.0, 0.068],
        );
    }
    // Flat arches of bricks on end over it and over the door, with three stones in each.
    for (at, half) in [(u, half + 0.1), (DOOR, 1.36)] {
        slab(
            s,
            C(0xb0503a),
            f,
            [at - half, at + half],
            [high + 0.13, high + 0.5],
            [0.0, 0.012],
        );
        for k in [-1.0, 0.0, 1.0] {
            bar(
                s,
                C(0x6f675e),
                f,
                [at + k * (half - 0.05), high + 0.12],
                [at + k * (half + 0.12), high + 0.54],
                0.22,
                [0.0, 0.05],
            );
        }
    }
    // The entrance: side lights over panels, and a light across the top.
    for (a, b) in [(-1.32, -HALF), (HALF, 1.32)] {
        slab(s, CREAM, f, [DOOR + a, DOOR + b], [STOOP, high + 0.12], [0.0, 0.05]);
        let (c, d) = (DOOR + a + 0.16, DOOR + b - 0.16);
        slab(
            s,
            SASH,
            f,
            [c - 0.03, d + 0.03],
            [FLOOR + 0.92, FLOOR + 2.02],
            [0.0, 0.058],
        );
        slab(s, C(0x9aa3a2), f, [c, d], [FLOOR + 0.95, FLOOR + 1.99], [0.0, 0.064]);
        slab(
            s,
            CREAM_SHADE,
            f,
            [c - 0.02, d + 0.02],
            [FLOOR + 0.12, FLOOR + 0.76],
            [0.0, 0.06],
        );
        slab(
            s,
            CREAM,
            f,
            [c + 0.04, d - 0.04],
            [FLOOR + 0.18, FLOOR + 0.7],
            [0.0, 0.07],
        );
    }
    slab(
        s,
        CREAM,
        f,
        [DOOR - 1.32, DOOR + 1.32],
        [FLOOR + HIGH, high + 0.12],
        [0.0, 0.055],
    );
    slab(
        s,
        SASH,
        f,
        [DOOR - 1.2, DOOR + 1.2],
        [FLOOR + HIGH + 0.14, high],
        [0.0, 0.062],
    );
    slab(
        s,
        PANES,
        f,
        [DOOR - 1.14, DOOR + 1.14],
        [FLOOR + HIGH + 0.2, high - 0.06],
        [0.0, 0.068],
    );
    // The letter box.
    slab(
        s,
        SASH,
        f,
        [DOOR - 1.06, DOOR - 0.8],
        [FLOOR + 0.42, FLOOR + 0.7],
        [0.0, 0.17],
    );
}

/// The faces of the bay with half their length, from the back to the front.
pub fn bay_faces() -> [(Face, f32); 3] {
    [0, 1, 2].map(|i| SITE.between(BAY[i], BAY[i + 1]))
}

/// Three pale stones over an opening, spread like a fan.
fn fan(s: &mut Scene, f: Face, u: f32, half: f32, y: f32) {
    slab(s, C(0xb0503a), f, [u - half, u + half], [y, y + 0.36], [0.0, 0.012]);
    for k in [-1.0, 0.0, 1.0] {
        bar(
            s,
            BAND,
            f,
            [u + k * (half - 0.05), y],
            [u + k * (half + 0.1), y + 0.42],
            0.15,
            [0.0, 0.05],
        );
    }
}

fn bay(s: &mut Scene) {
    for (i, (f, half)) in bay_faces().into_iter().enumerate() {
        slab(s, BRICK, f, [-half, half], [FOOT, EAVE], [-0.2, 0.0]);
        stone_foot(s, f, [-half, half]);
        for (floor, y) in [(FLOOR, [0.8, 2.75]), (SECOND, [0.55, 2.3])] {
            if i == 1 {
                let y = [floor + 1.75, floor + 2.5];
                slab(s, CREAM, f, [-0.8, 0.8], [y[0] - 0.1, y[1] + 0.1], [0.0, 0.04]);
                slab(s, BAND, f, [-0.95, 0.95], [y[0] - 0.24, y[0] - 0.1], [0.0, 0.09]);
                slab(s, C(0x8e9c9c), f, [-0.7, 0.7], y, [0.0, 0.05]);
                if floor == FLOOR {
                    fan(s, f, 0.0, 0.8, y[1] + 0.11);
                }
            } else {
                window(s, f, 0.0, 0.4, y.map(|y| floor + y));
                if floor == FLOOR {
                    fan(s, f, 0.0, 0.42, floor + y[1] + 0.11);
                }
            }
        }
    }
    slab(
        s,
        SASH,
        bay_faces()[1].0,
        [-0.4, 0.4],
        [FLOOR - 0.8, FLOOR - 0.55],
        [0.0, 0.075],
    );
    // A gable over it, wider than the bay is at its front.
    let (from, to) = (BAY[3][1], BAY[0][1]);
    let middle = (from + to) / 2.0;
    let reach = (to - from) / 2.0 + 0.6;
    let (top, out) = (EAVE + PITCH * reach, BAY[1][0] - OVER);
    // Where its ridge meets the main roof.
    let meets = MIDDLE - (RIDGE - top) / PITCH;
    for way in [-1.0, 1.0] {
        let v = middle + way * reach;
        SITE.slope(
            s,
            [SHINGLE, CREAM_SHADE],
            &[
                [out, top, middle],
                [meets, top, middle],
                [-OVER, EAVE, v],
                [out, EAVE, v],
            ],
        );
        let f = SITE.left(BAY[1][0]);
        bar(
            s,
            CREAM,
            f,
            [-middle, top - 0.13],
            [-v, EAVE - 0.13],
            0.2,
            [OVER - 0.09, OVER],
        );
        for i in 1..7 {
            let along = 0.46 * i as f32;
            let y = top - PITCH * along;
            slab(
                s,
                CREAM,
                f,
                [-middle - way * along - 0.06, -middle - way * along + 0.06],
                [y - 0.3, y - 0.12],
                [0.0, OVER - 0.1],
            );
        }
    }
    let f = SITE.left(BAY[1][0]);
    let half = reach - 0.6;
    prism(
        s,
        BRICK,
        f,
        &[
            [-middle - half, EAVE],
            [-middle + half, EAVE],
            [-middle + half, EAVE + PITCH * 0.6 - 0.14],
            [-middle, top - 0.14],
            [-middle - half, EAVE + PITCH * 0.6 - 0.14],
        ],
        [-0.2, 0.0],
    );
    SITE.level(
        s,
        CREAM_SHADE,
        &[[0.0, from], [BAY[1][0], from], [BAY[1][0], to], [0.0, to]],
        EAVE - 0.005,
        false,
    );
}

/// A pair of windows with four panes in each, over fixed lights of two panes.
fn pair(s: &mut Scene, f: Face, u: f32) {
    let (low, high) = (FLOOR + 0.12, FLOOR + 2.4);
    let split = low + 0.8;
    slab(s, CREAM, f, [u - 1.0, u + 1.0], [low - 0.08, high + 0.1], [0.0, 0.05]);
    for x in [u - 0.46, u + 0.46] {
        slab(s, C(0xefe8d2), f, [x - 0.42, x + 0.42], [low, high], [0.0, 0.06]);
        let middle = (split + high) / 2.0;
        for y in [
            [low + 0.05, split - 0.05],
            [split + 0.05, middle - 0.02],
            [middle + 0.02, high - 0.05],
        ] {
            for [a, b] in [[x - 0.37, x - 0.015], [x + 0.015, x + 0.37]] {
                slab(s, PANES, f, [a, b], y, [0.0, 0.068]);
            }
        }
    }
}

fn low_part(s: &mut Scene) {
    let [u0, v0, u1, v1] = LOW;
    let (boards, line) = (C(0xe6d9ac), C(0xc6b988));
    let (east, back) = (SITE.left(u0), SITE.behind(v1));
    let opening = Gap::new(-BACK_DOOR, 0.5, [BACK_STOOP - 0.06, FLOOR + 2.12], 0.0);
    slab(
        s,
        boards,
        east,
        [-v1, -NOTCH[1] - 0.105],
        [FLOOR - 0.3, 32.3],
        [-0.12, 0.0],
    );
    brickwork(s, boards, back, [-u1, -u0], [FLOOR - 0.3, 32.3], 0.12, &[opening]);
    for (f, u) in [
        (east, [-v1, -v0 - 0.0]),
        (back, [-u1, -BACK_DOOR - 0.62]),
        (back, [-BACK_DOOR + 0.62, -u0]),
    ] {
        clapboards(s, line, f, u, [FLOOR - 0.25, 31.9], 0.178);
    }
    for (f, u) in [(east, [-v1, -v0]), (back, [-u1, -u0])] {
        stone_foot(s, f, u);
        slab(s, CREAM, f, u, [31.9, 32.28], [0.0, 0.07]);
    }
    pair(s, east, -PAIRS[0]);
    pair(s, back, -PAIRS[1]);
    for x in [-BACK_DOOR - 0.56, -BACK_DOOR + 0.56] {
        slab(
            s,
            CREAM,
            back,
            [x - 0.06, x + 0.06],
            [BACK_STOOP + 0.005, FLOOR + 2.12],
            [0.0, 0.03],
        );
    }
    slab(
        s,
        CREAM,
        back,
        [-BACK_DOOR - 0.62, -BACK_DOOR + 0.62],
        [FLOOR + 2.12, FLOOR + 2.3],
        [0.0, 0.035],
    );
    // The post of rough stone at its corner.
    stone_post(s, [u0 + 0.187, v1 - 0.187], [FOOT - 0.4, 31.95]);
    // The white door to the basement.
    slab(s, SASH, back, [-1.5, -0.55], [FOOT - 0.4, 28.3], [0.0, 0.07]);
    slab(s, C(0xe9ebea), back, [-1.42, -0.63], [FOOT - 0.4, 28.22], [0.0, 0.08]);
    for (a, b) in [
        ([-1.33, -1.06], [27.35, 28.08]),
        ([-0.99, -0.72], [27.35, 28.08]),
        ([-1.33, -1.06], [26.4, 27.2]),
        ([-0.99, -0.72], [26.4, 27.2]),
    ] {
        slab(s, C(0xd3d6d5), back, a, b, [0.0, 0.086]);
    }
    // The flat roof with its cornice.
    let edge = 0.45;
    SITE.cuboid(s, CREAM, [u0 - edge, u1 - 0.005], [32.28, 32.4], [v0 + 0.04, v1 + edge]);
    SITE.level(
        s,
        C(0x5c5b5a),
        &[
            [u0 - edge, v0 + 0.04],
            [u1 - 0.005, v0 + 0.04],
            [u1 - 0.005, v1 + edge],
            [u0 - edge, v1 + edge],
        ],
        32.42,
        true,
    );
    for i in 0..6 {
        let v = v0 + 0.25 + 0.6 * i as f32;
        if v < v1 {
            SITE.cuboid(s, CREAM, [u0 - 0.34, u0 - 0.07], [32.12, 32.28], [v - 0.05, v + 0.05]);
        }
    }
    // The metal roof over the landing.
    let [a, _, _, d] = BACK_STAIR;
    let ink = [M(Mat::Steel), CREAM_SHADE];
    SITE.slope(
        s,
        ink,
        &[
            [a - 0.15, 31.78, v1 + 0.075],
            [LANDING_END + 0.15, 31.78, v1 + 0.075],
            [LANDING_END + 0.15, 31.52, d + 0.15],
            [a - 0.15, 31.52, d + 0.15],
        ],
    );
    for (u, v) in [
        ([a, LANDING_END + 0.06], [d - 0.16, d]),
        ([a, a + 0.15], [v1 + 0.08, d - 0.16]),
        ([LANDING_END - 0.09, LANDING_END + 0.06], [v1 + 0.08, d - 0.16]),
    ] {
        SITE.cuboid(s, CREAM, u, [31.28, 31.46], v);
    }
    for [a, b] in BACK_RAILS {
        let (f, half) = SITE.between(a, b);
        slab(
            s,
            CREAM,
            f,
            [-half, half],
            [BACK_STOOP + 0.08, BACK_STOOP + 0.13],
            [-0.03, 0.03],
        );
        slab(
            s,
            CREAM,
            f,
            [-half, half],
            [BACK_STOOP + 0.86, BACK_STOOP + 0.92],
            [-0.04, 0.04],
        );
        for i in 1..(half / 0.06) as usize {
            let u = -half + 0.12 * i as f32;
            slab(
                s,
                CREAM,
                f,
                [u - 0.018, u + 0.018],
                [BACK_STOOP + 0.13, BACK_STOOP + 0.86],
                [-0.018, 0.018],
            );
        }
    }
    let p = SITE.p3(BACK_DOOR, 31.2, (v1 + d) / 2.0);
    lathe(
        s,
        M(Mat::SignGlow),
        [p.x, p.z],
        &[(p.y, 0.02), (p.y, 0.16), (p.y + 0.07, 0.17)],
        14,
        0.0,
    );
    lathe(
        s,
        SASH,
        [p.x, p.z],
        &[(p.y + 0.07, 0.19), (p.y + 0.12, 0.19), (p.y + 0.38, 0.03)],
        14,
        0.0,
    );
    // The pipe from the gutters in the corner, and the meter for power with its conduit.
    slab(
        s,
        CREAM,
        SITE.behind(REAR),
        [-NOTCH[0] - 0.14, -NOTCH[0] - 0.05],
        [27.0, 32.3],
        [0.0, 0.1],
    );
    let (grey, f) = (C(0x9aa0a2), SITE.left(0.0));
    slab(
        s,
        grey,
        f,
        [-POWER - 0.025, -POWER + 0.025],
        [28.75, 32.6],
        [0.081, 0.13],
    );
    slab(s, grey, f, [-POWER - 0.13, -POWER + 0.13], [28.3, 28.75], [0.05, 0.2]);
    ring(s, C(0xc9d2d4), f, [-POWER, 28.58], 0.02, 0.1, [0.2, 0.24]);
    slab(s, grey, f, [-POWER - 0.08, -POWER + 0.08], [27.75, 27.95], [0.05, 0.16]);
}

/// A gable of the roof: boards along it with brackets, and a piece of cornice at each foot. `middle` is in the face's own `u`.
fn verge(s: &mut Scene, f: Face, middle: f32, half: f32, top: f32) {
    let end = half + OVER;
    let y = |along: f32| top - PITCH * along;
    for way in [-1.0, 1.0] {
        let at = |along: f32| middle + way * along;
        bar(
            s,
            CREAM,
            f,
            [middle, top - 0.13],
            [at(end), y(end) - 0.13],
            0.2,
            [0.52, 0.6],
        );
        bar(
            s,
            CREAM,
            f,
            [middle, top - 0.3],
            [at(end - 0.6), y(end - 0.6) - 0.3],
            0.2,
            [0.0, 0.1],
        );
        let mut along = 0.42;
        while along < end - 0.75 {
            slab(
                s,
                CREAM,
                f,
                [at(along) - 0.06, at(along) + 0.06],
                [y(along) - 0.3, y(along) - 0.12],
                [0.1, 0.5],
            );
            along += 0.42;
        }
        let foot = [at(end).min(at(end - 1.5)), at(end).max(at(end - 1.5))];
        slab(s, CREAM, f, foot, [EAVE - 0.2, EAVE - 0.03], [0.0, 0.58]);
        slab(
            s,
            CREAM_SHADE,
            f,
            [foot[0] + 0.1, foot[1] - 0.1],
            [EAVE - 0.34, EAVE - 0.2],
            [0.0, 0.4],
        );
    }
}

/// The eaves along a side of the house: gutter, board and brackets. `way` is -1 for the eastern side and 1 for the western.
fn eaves(s: &mut Scene, wall: f32, way: f32, [from, to]: [f32; 2]) {
    let across = |a: f32, b: f32| {
        [
            (wall + way * a).min(wall + way * b),
            (wall + way * a).max(wall + way * b),
        ]
    };
    SITE.cuboid(
        s,
        CREAM,
        across(OVER - 0.09, OVER),
        [EAVE - 0.17, EAVE - 0.03],
        [from, to],
    );
    SITE.cuboid(s, CREAM, across(0.0, 0.08), [EAVE - 0.4, EAVE - 0.1], [from, to]);
    for i in 0..((to - from) / 0.55) as usize {
        let v = from + 0.3 + 0.55 * i as f32;
        SITE.cuboid(
            s,
            CREAM,
            across(0.08, OVER - 0.12),
            [EAVE - 0.22, EAVE - 0.06],
            [v - 0.05, v + 0.05],
        );
    }
}

fn roofs(s: &mut Scene) {
    let (front, cut, back) = (-0.6, NOTCH[1] + 0.7, REAR + 0.6);
    let ink = [SHINGLE, CREAM_SHADE];
    let peak = (NOTCH[0] + WIDE) / 2.0;
    let mut side = |[a, ya]: [f32; 2], [b, yb]: [f32; 2], from: f32, to: f32| {
        SITE.slope(s, ink, &[[a, ya, from], [a, ya, to], [b, yb, to], [b, yb, from]])
    };
    side([MIDDLE, RIDGE], [-OVER, EAVE], front, cut);
    side([MIDDLE, RIDGE], [WIDE + OVER, EAVE], front, cut);
    side([peak, wing(peak)], [WIDE + OVER, EAVE], cut, back);
    side([peak, wing(peak)], [NOTCH[0] - OVER, EAVE], NOTCH[1] + 0.1, back);
    verge(s, SITE.facing(0.0), MIDDLE, MIDDLE, RIDGE);
    verge(s, SITE.behind(REAR), -peak, WIDE - peak, wing(peak));
    // Of the back gable only the half over the low part is free.
    let f = SITE.behind(NOTCH[1] + 0.1);
    bar(
        s,
        CREAM,
        f,
        [-MIDDLE, RIDGE - 0.13],
        [OVER, EAVE - 0.13],
        0.2,
        [0.52, 0.6],
    );
    for i in 1..13 {
        let u = MIDDLE - 0.42 * i as f32;
        slab(
            s,
            CREAM,
            f,
            [-u - 0.06, -u + 0.06],
            [slope(u) - 0.3, slope(u) - 0.12],
            [0.0, 0.5],
        );
    }
    slab(s, CREAM, f, [-0.8, OVER], [EAVE - 0.2, EAVE - 0.03], [0.0, 0.58]);
    eaves(s, WIDE, 1.0, [0.0, REAR]);
    eaves(s, 0.0, -1.0, [0.0, BAY[3][1] - 0.6]);
    eaves(s, 0.0, -1.0, [BAY[0][1] + 0.6, NOTCH[1] + 0.1]);
    eaves(s, NOTCH[0], -1.0, [NOTCH[1] + 0.75, REAR]);
    for ([u, v], half, high) in [
        ([0.45, 3.3], [0.32, 0.5], 39.2),
        ([WIDE - 0.45, 3.3], [0.32, 0.5], 39.3),
        ([peak, REAR - 0.62], [0.5, 0.34], 39.2),
        ([3.35, NOTCH[1] - 0.45], [0.45, 0.3], 40.0),
    ] {
        SITE.chimney(s, BRICK, [u, v], half, [TOP + 0.12, high]);
    }
}

/// A post of rough stone, each course a little different.
fn stone_post(s: &mut Scene, [u, v]: [f32; 2], [low, high]: [f32; 2]) {
    let count = ((high - low) / 0.33).round();
    let tall = (high - low) / count;
    for i in 0..count as usize {
        let y = low + tall * i as f32;
        let more = 0.02 * ((i * 7 + (u.abs() * 3.0) as usize) % 3) as f32;
        SITE.cuboid(
            s,
            C([0x9a9284, 0x8a8376, 0xa59c8b, 0x7d776c][(i + (v.abs() * 2.0) as usize) % 4]),
            [u - POST + more, u + POST - more],
            [y, y + tall - 0.012],
            [v - POST + more, v + POST - more],
        );
        SITE.cuboid(
            s,
            C(0x6d675e),
            [u - POST + 0.05, u + POST - 0.05],
            [y + tall - 0.012, y + tall],
            [v - POST + 0.05, v + POST - 0.05],
        );
    }
}

fn porch(s: &mut Scene) {
    for [u, v] in POSTS {
        stone_post(s, [u, v], [STOOP, BEAM[0] - 0.11]);
        SITE.cuboid(
            s,
            C(0xa59c8b),
            [u - POST - 0.04, u + POST + 0.04],
            [BEAM[0] - 0.11, BEAM[0]],
            [v - POST - 0.04, v + POST + 0.04],
        );
    }
    for [a, b] in RAILS {
        balusters(s, CREAM, &SITE, &[a, b], STOOP);
    }
    let [low, high] = BEAM;
    let (left, inner, right, near, bend, far) = (-3.65, -3.05, WIDE - 0.3, -3.15, 1.85, 6.1);
    for (u, v) in [
        ([left - 0.2, right + 0.2], [near - 0.2, near + 0.2]),
        ([left - 0.2, left + 0.2], [near + 0.2, bend + 0.2]),
        ([left + 0.2, 0.0], [bend - 0.2, bend + 0.2]),
        ([inner - 0.2, inner + 0.2], [bend + 0.2, far + 0.2]),
        ([inner + 0.2, 0.0], [far - 0.2, far + 0.2]),
        ([right - 0.2, right + 0.2], [near + 0.2, 0.0]),
    ] {
        SITE.cuboid(s, CREAM, u, [low, high], v);
    }
    // The pale blue ceiling.
    let blue = C(0xc3d0da);
    for [a, c, b, d] in [
        [left + 0.2, near + 0.2, right - 0.2, 0.0],
        [left + 0.2, 0.0, 0.0, bend - 0.2],
        [inner + 0.2, bend + 0.2, 0.0, far - 0.2],
    ] {
        SITE.level(s, blue, &[[a, c], [b, c], [b, d], [a, d]], low + 0.2, false);
    }
    // Its roof: low slopes to the walls, and a taller one over the corner with a knob.
    let (a, a2, b, c, d) = (left - 0.6, inner - 0.6, right + 0.6, near - 0.6, far + 0.6);
    let (edge, top) = (32.0, 32.75);
    SITE.slope(
        s,
        [SHINGLE, CREAM_SHADE],
        &[[0.0, edge, c], [b, edge, c], [b, top, -0.01], [0.0, top, -0.01]],
    );
    SITE.slope(
        s,
        [SHINGLE, CREAM_SHADE],
        &[[a2, edge, 2.0], [a2, edge, d], [-0.01, top, d - 1.0], [-0.01, top, 2.0]],
    );
    SITE.slope(
        s,
        [SHINGLE, CREAM_SHADE],
        &[[a2, edge, d], [-0.01, edge, d], [-0.01, top, d - 1.0]],
    );
    let last = bend + 0.6;
    let peak = [(a + 0.25) / 2.0, 33.5, (c + last) / 2.0];
    let ring = [
        [a, edge + 0.01, c],
        [0.25, edge + 0.01, c],
        [0.25, edge + 0.01, last],
        [a, edge + 0.01, last],
    ];
    for i in 0..4 {
        SITE.slope(s, [SHINGLE, CREAM_SHADE], &[ring[i], ring[(i + 1) % 4], peak]);
    }
    let knob = SITE.p3(peak[0], peak[1], peak[2]);
    lathe(
        s,
        C(0x8f4a3c),
        [knob.x, knob.z],
        &[
            (knob.y - 0.06, 0.12),
            (knob.y + 0.06, 0.08),
            (knob.y + 0.12, 0.13),
            (knob.y + 0.24, 0.02),
        ],
        10,
        0.0,
    );
    for (u, v) in [
        ([a, b], [c, c + 0.12]),
        ([a, a + 0.12], [c + 0.12, last]),
        ([a + 0.12, a2 + 0.12], [last - 0.12, last]),
        ([a2, a2 + 0.12], [last, d]),
        ([a2 + 0.12, 0.0], [d - 0.12, d]),
        ([b - 0.12, b], [c + 0.12, 0.0]),
    ] {
        SITE.cuboid(s, CREAM, u, [edge - 0.13, edge - 0.01], v);
    }
    // Pairs of small brackets over each post at the front.
    for u in [left, -0.2, 5.05, right] {
        for x in [-0.14, 0.14] {
            SITE.cuboid(
                s,
                CREAM,
                [u + x - 0.05, u + x + 0.05],
                [high - 0.2, high],
                [near - 0.42, near - 0.2],
            );
        }
    }
    for (u, v) in [(DOOR - 0.5, -1.7), (-1.9, 1.2)] {
        let p = SITE.p3(u, low + 0.2, v);
        lathe(s, SASH, [p.x, p.z], &[(p.y - 0.1, 0.05), (p.y, 0.07)], 8, 0.0);
        lathe(
            s,
            M(Mat::SignGlow),
            [p.x, p.z],
            &[(p.y - 0.24, 0.02), (p.y - 0.2, 0.055), (p.y - 0.1, 0.045)],
            8,
            0.0,
        );
    }
}

fn yard_things(s: &mut Scene) {
    // The gas meter before the porch.
    let p = SITE.at(METER[0], METER[1]);
    let f = Face::new(up(p, 0.0), SITE.turned(-Vec2::Y));
    let grey = C(0x8e979c);
    slab(s, grey, f, [-0.12, 0.14], [0.3, 0.62], [-0.1, 0.1]);
    slab(s, C(0xd6d8d6), f, [-0.15, 0.17], [0.66, 0.92], [-0.12, 0.05]);
    for (a, b) in [
        ([-0.3, -0.3], [-0.3, 0.7]),
        ([-0.3, 0.7], [0.02, 0.7]),
        ([0.3, 0.45], [0.3, 0.8]),
        ([0.14, 0.45], [0.33, 0.45]),
    ] {
        bar(s, grey, f, a, b, 0.05, [-0.03, 0.03]);
    }
    disc(s, grey, f, [-0.3, 0.45], 0.1, 0.05);
    // The flood light in the lawn.
    let p = SITE.at(FLOOD[0], FLOOD[1]);
    s.mat(Mat::Charcoal)
        .block(up(p, 0.12), Vec3::X, Vec3::new(0.05, 0.3, 0.05));
    s.mat(Mat::Charcoal)
        .block(up(p, 0.38), Vec3::X, Vec3::new(0.3, 0.26, 0.26));
    for line in fences() {
        outdoors::fence(s, &line, MESH, (0.16, 0.012), Mat::Metal);
    }
    for ends in BLOCK_WALLS {
        yard::low_wall(s, &block_wall(ends), 0.2, [0.5, 1.4], Mat::Concrete);
        yard::low_wall(s, &block_wall(ends), 0.27, [-1.4, 1.47], Mat::RedBrick);
    }
    // Brick posts at the gate in that wall.
    for v in [BLOCK_WALLS[0][1], BLOCK_WALLS[1][0]] {
        let p = SITE.at(BLOCKS, v);
        s.mat(Mat::RedBrick)
            .block(up(p, 0.75), Vec3::X, Vec3::new(0.42, 1.9, 0.42));
        s.mat(Mat::Concrete)
            .block(up(p, 1.75), Vec3::X, Vec3::new(0.5, 0.1, 0.5));
    }
    for v in COOLERS {
        yard::cooler(s, SITE.at(11.95, v), map::ground(SITE.at(11.95, v)), Vec2::X);
    }
    // Trunks of the crape myrtle, with its crown of pink flowers.
    let p = SITE.at(MYRTLE[0], MYRTLE[1]);
    for i in 0..5 {
        let way = Vec2::from_angle(i as f32 * 1.26 + 0.3);
        let (from, to) = (up(p + way * 0.12, 0.0), up(p + way * 0.75, 2.6));
        let along = (to - from).normalize();
        let side = along.cross(Vec3::Y).normalize();
        s.mat(Mat::Bark).tilted_block(
            (from + to) / 2.0,
            along,
            side.cross(along).normalize(),
            Vec3::new(from.distance(to), 0.09, 0.09),
        );
    }
    for i in 0..11 {
        let turn = i as f32 * 2.4;
        let out = 1.75 * (i as f32 / 11.0).sqrt();
        let mat = if i % 3 == 1 { Mat::Green } else { Mat::Rose };
        s.mat(mat).tuft(
            up(
                p + Vec2::from_angle(turn) * out,
                3.5 - 0.35 * out + 0.12 * (i % 3) as f32,
            ),
            Vec3::new(0.95, 0.75, 0.95),
        );
    }
    for ([u, v], size) in SHRUBS {
        outdoors::shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
}
