//! The walls of the gym's building. All openings are in one table: the walls, the windows in them, the paint inside
//! and what a player feels are made from it.

use super::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// So many panes across and up, and whether pale stone frames it.
    Window([usize; 2], bool),
    /// The arched window on the yard.
    Arch,
    /// A pair of doors with glass at both sides and above.
    Glazed,
    /// A plain opening, with a door or without.
    Open,
    /// An opening of a porch, in a frame of pale stone.
    Porch,
}
use self::Kind::*;

pub struct Hole {
    /// Its middle, on the line of its wall.
    pub at: [f32; 2],
    pub half: f32,
    pub y: [f32; 2],
    pub kind: Kind,
}

const fn hole(u: f32, v: f32, half: f32, foot: f32, top: f32, kind: Kind) -> Hole {
    Hole {
        at: [u, v],
        half,
        y: [foot, top],
        kind,
    }
}

pub const DOOR: f32 = GROUND + 2.15;
pub const STAGE_TOP: f32 = 33.95;

pub const HOLES: &[Hole] = &[
    // The gym's windows to Washington Avenue, and the doors from the yard.
    hole(12.0, 85.4, 1.3, 31.85, 35.3, Window([3, 3], false)),
    hole(21.85, 85.4, 1.3, 31.85, 35.3, Window([3, 3], false)),
    hole(31.5, 85.4, 1.3, 31.85, 35.3, Window([3, 3], false)),
    hole(10.7, 56.4, 1.5, FLOOR, 34.35, Glazed),
    hole(15.6, 56.4, 1.5, FLOOR, 34.35, Glazed),
    hole(26.9, 56.4, 1.5, FLOOR, 34.35, Glazed),
    hole(31.0, 56.4, 1.5, FLOOR, 34.35, Glazed),
    hole(21.15, 56.4, 2.7, FLOOR, 35.2, Open),
    hole(21.15, 52.6, 1.5, 31.4, 34.7, Arch),
    hole(10.7, 53.2, 1.35, FLOOR, 34.2, Porch),
    hole(15.6, 53.2, 1.35, FLOOR, 34.2, Porch),
    hole(26.9, 53.2, 1.35, FLOOR, 34.2, Porch),
    hole(31.0, 53.2, 1.35, FLOOR, 34.2, Porch),
    // Out of the gym to the west, and beside and on to the stage in the east.
    hole(6.4, 67.6, 0.95, GROUND, DOOR, Open),
    hole(6.4, 58.2, 0.5, FLOOR, FLOOR + 2.15, Open),
    hole(36.8, 83.4, 0.5, GROUND, DOOR, Open),
    hole(36.8, 65.6, 0.5, GROUND, DOOR, Open),
    hole(36.8, 58.2, 0.5, FLOOR, FLOOR + 2.15, Open),
    hole(36.8, 74.3, 5.4, STAGE, STAGE_TOP, Open),
    // The western part.
    hole(4.3, 88.1, 1.15, 29.75, 33.9, Window([3, 3], true)),
    hole(-1.9, 88.1, 0.6, 30.5, 33.0, Window([2, 2], true)),
    hole(-4.7, 88.1, 0.6, 30.5, 33.0, Window([2, 2], true)),
    hole(-7.0, 82.6, 1.15, 29.75, 33.9, Window([3, 3], true)),
    hole(-7.0, 76.7, 0.5, GROUND, DOOR, Open),
    hole(-7.0, 74.2, 0.5, 30.5, 32.6, Window([2, 2], true)),
    hole(-7.0, 72.0, 0.5, 30.5, 32.6, Window([2, 2], true)),
    hole(-7.0, 69.8, 0.5, 30.5, 32.6, Window([2, 2], true)),
    // The eastern part.
    hole(39.8, 87.3, 1.15, 29.75, 33.9, Window([3, 3], true)),
    hole(45.0, 87.3, 0.6, 30.5, 33.0, Window([2, 2], true)),
    hole(47.1, 83.2, 1.15, 29.75, 33.9, Window([3, 3], true)),
    // Between the rooms.
    hole(-2.0, 78.05, 0.5, GROUND, DOOR, Open),
    hole(4.9, 78.05, 0.5, GROUND, DOOR, Open),
    hole(1.5, 75.35, 0.5, GROUND, DOOR, Open),
    hole(43.0, 68.05, 0.5, STAGE, STAGE + 2.15, Open),
    hole(43.0, 80.55, 0.5, STAGE, STAGE + 2.15, Open),
    hole(39.8, 59.7, 0.45, FLOOR, FLOOR + 2.1, Open),
    hole(43.9, 59.7, 0.45, FLOOR, FLOOR + 2.1, Open),
];

/// The outer faces from left to right as seen from outside, and how high each goes. The ones on the gym also part it from the rooms beside it.
const OUTER: &[([f32; 2], [f32; 2], f32, f32)] = &[
    ([36.8, 85.4], [6.4, 85.4], 27.5, 39.1),
    ([6.4, 56.4], [36.8, 56.4], 28.3, 39.1),
    ([6.4, 85.4], [6.4, 56.4], 28.3, 39.1),
    ([36.8, 56.4], [36.8, 85.4], 28.3, 39.1),
    ([6.4, 88.1], [-7.0, 88.1], 27.5, 35.4),
    ([-7.0, 88.1], [-7.0, 66.0], 28.0, 35.4),
    ([-7.0, 66.0], [6.4, 66.0], 28.3, 35.4),
    ([6.4, 85.4], [6.4, 88.1], 27.5, 35.4),
    ([47.1, 87.3], [36.8, 87.3], 27.5, 36.1),
    ([47.1, 56.4], [47.1, 87.3], 27.8, 36.1),
    ([36.8, 87.3], [36.8, 85.4], 27.5, 36.1),
    ([36.8, 56.4], [47.1, 56.4], 28.3, 36.5),
    ([-3.2, 66.0], [-3.2, 57.0], 29.5, 36.5),
    ([-3.2, 57.0], [6.4, 57.0], 29.5, 36.5),
    ([18.0, 52.6], [24.3, 52.6], 30.2, 37.6),
    ([18.0, 56.4], [18.0, 52.6], 30.2, 37.6),
    ([24.3, 52.6], [24.3, 56.4], 30.2, 37.6),
    ([8.2, 53.2], [18.0, 53.2], 30.2, 36.5),
    ([24.3, 53.2], [33.3, 53.2], 30.2, 36.5),
];

/// The middle lines of the thin walls inside, with their feet and heads.
const INNER: &[([f32; 2], [f32; 2], f32, f32)] = &[
    ([-6.7, 78.05], [6.4, 78.05], GROUND, 34.3),
    ([-6.7, 75.35], [3.45, 75.35], GROUND, 34.3),
    ([3.45, 66.3], [3.45, 75.5], GROUND, 34.3),
    ([-0.25, 78.2], [-0.25, 87.8], GROUND, 34.3),
    ([36.8, 68.05], [46.8, 68.05], GROUND, 35.1),
    ([36.8, 80.55], [46.8, 80.55], GROUND, 35.1),
    ([36.8, 63.0], [46.8, 63.0], GROUND, 35.7),
    ([36.8, 59.7], [46.8, 59.7], FLOOR, 34.3),
    ([41.9, 59.85], [41.9, 62.85], FLOOR, 34.3),
];

/// The openings on a line, each with the distance of its middle from the start.
fn along(a: [f32; 2], b: [f32; 2]) -> Vec<(f32, &'static Hole)> {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let way = (b - a).normalize();
    HOLES
        .iter()
        .filter_map(|h| {
            let from = Vec2::from(h.at) - a;
            let at = from.dot(way);
            (from.perp_dot(way).abs() < 0.36 && at > h.half && at < a.distance(b) - h.half + 0.01).then_some((at, h))
        })
        .collect()
}

pub fn build(m: &mut Model) {
    // The wall under an opening ends a little below the floor there.
    let cut = |a, b| {
        along(a, b)
            .iter()
            .map(|(at, h)| {
                [
                    at - h.half,
                    at + h.half,
                    if matches!(h.kind, Window(..) | Arch) {
                        h.y[0]
                    } else {
                        h.y[0] - 0.01
                    },
                    h.y[1],
                ]
            })
            .collect::<Vec<_>>()
    };
    for &(a, b, low, high) in OUTER {
        let way = (Vec2::from(b) - Vec2::from(a)).normalize();
        // The outside is to the right of the way in the plan's own axes.
        let back = -Vec2::new(way.y, -way.x) * THICK / 2.0;
        let [p, q] = [a, b].map(|c| SITE.at(c[0] + back.x, c[1] + back.y));
        m.wall(Mat::OrangeBrick, p, q, THICK, low, high, &cut(a, b));
    }
    for &(a, b, low, high) in INNER {
        m.wall(
            Mat::Putty,
            SITE.at(a[0], a[1]),
            SITE.at(b[0], b[1]),
            0.3,
            low,
            high,
            &cut(a, b),
        );
    }
    // The part of the gym's front with the name stands forward, and is higher.
    for plan in [[18.0, 85.41, 20.55, 85.85], [23.15, 85.41, 25.7, 85.85]] {
        m.solid(Mat::OrangeBrick, SITE.plan(plan), 27.5, 39.1);
    }
    m.solid(Mat::OrangeBrick, SITE.plan([20.55, 85.41, 23.15, 85.85]), 27.5, 31.85);
    m.solid(Mat::OrangeBrick, SITE.plan([20.55, 85.41, 23.15, 85.85]), 35.3, 39.1);
    m.solid(Mat::OrangeBrick, SITE.plan([18.0, 85.1, 25.7, 85.85]), 39.1, 39.75);
    // Roofs. Their undersides are the ceilings.
    for (plan, low, high, mat) in [
        (HALL, 37.85, 38.2, Mat::Trim),
        ([WEST[0], WEST[1], WEST[2] - 0.015, WEST[3]], 34.3, 34.65, Mat::Trim),
        (KITCHEN, 34.3, 35.8, Mat::Trim),
        ([EAST[0] + 0.015, EAST[1], EAST[2], EAST[3]], 35.1, 35.4, Mat::Charcoal),
        (WASH, 34.3, 35.8, Mat::Trim),
        (SEAT, 35.3, 36.85, Mat::Trim),
        ([8.2, 53.5, 18.0, 56.4], 34.5, 35.8, Mat::Trim),
        ([24.3, 53.5, 33.3, 56.4], 34.5, 35.8, Mat::Trim),
    ] {
        m.solid(mat, SITE.plan(plan), low, high);
        m.show(Mat::Roof, SITE.plan(plan), high, high + 0.03);
    }
}

/// The openings of a wall for the drawing of a face whose middle is at `half`.
fn gaps(a: [f32; 2], b: [f32; 2], half: f32) -> Vec<Gap> {
    along(a, b)
        .iter()
        .map(|(at, h)| Gap::new(at - half, h.half, h.y, 0.0))
        .collect()
}

/// Paint on the inside of a room: bands of colour from the floor up, cut where the openings are.
fn painted(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], bands: &[(Ink, f32, f32)], sides: &[usize]) {
    // As seen from inside: each from its left to its right.
    let lines = [
        ([u0, v1], [u1, v1]),
        ([u1, v1], [u1, v0]),
        ([u1, v0], [u0, v0]),
        ([u0, v0], [u0, v1]),
    ];
    for &i in sides {
        let (a, b) = lines[i];
        let (f, half) = SITE.between(a, b);
        let gaps = gaps(a, b, half);
        for &(paint, low, high) in bands {
            brickwork(
                s,
                paint,
                f.moved(0.0, 0.0, 0.02),
                [-half + 0.02, half - 0.02],
                [low, high],
                0.018,
                &gaps,
            );
        }
    }
}

/// A window of panes in a metal frame. `d` is how far out of the face its glass is.
pub fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], [across, up]: [usize; 2], d: f32) {
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [u - half + 0.02, u + half - 0.02],
        [low + 0.02, high - 0.02],
        [d - 0.01, d + 0.01],
    );
    for i in 0..=across {
        let x = (u - half + 2.0 * half * i as f32 / across as f32).clamp(u - half + 0.035, u + half - 0.035);
        slab(s, FRAME, f, [x - 0.035, x + 0.035], [low, high], [d - 0.05, d + 0.05]);
    }
    for i in 0..=up {
        let y = (low + (high - low) * i as f32 / up as f32).clamp(low + 0.035, high - 0.035);
        slab(
            s,
            FRAME,
            f,
            [u - half, u + half],
            [y - 0.035, y + 0.035],
            [d - 0.046, d + 0.046],
        );
    }
}

/// A frame of pale stone round an opening.
pub fn stone(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], wide: f32, foot: bool) {
    // It goes a little over the edge of the opening on every side.
    let over = 0.012;
    for x in [[u - half - wide, u - half + over], [u + half - over, u + half + wide]] {
        slab(s, STONE, f, x, [low, high], [-0.02, 0.06]);
    }
    slab(
        s,
        STONE,
        f,
        [u - half - wide, u + half + wide],
        [high - over, high + wide],
        [-0.02, 0.06],
    );
    if foot {
        slab(
            s,
            STONE,
            f,
            [u - half - wide, u + half + wide],
            [low - wide, low + over],
            [-0.02, 0.08],
        );
    }
}

pub fn draw(s: &mut Scene) {
    for &(a, b, low, high) in OUTER {
        let (f, half) = SITE.between(a, b);
        let gym = high > 39.0;
        // A thin pale edge on the gym, and a band in two steps on the lower parts.
        if gym {
            slab(
                s,
                STONE,
                f,
                [-half - 0.05, half + 0.05],
                [high - 0.05, high + 0.1],
                [-THICK - 0.05, 0.05],
            );
        } else {
            slab(s, STONE, f, [-half, half], [high - 0.75, high - 0.35], [0.0, 0.05]);
            slab(
                s,
                STONE,
                f,
                [-half - 0.1, half + 0.1],
                [high - 0.35, high + 0.05],
                [-THICK - 0.05, 0.1],
            );
        }
        // The foot of the walls towards Washington Avenue and the car park stands out.
        if low < 28.1 && !gym {
            let gaps = gaps(a, b, half);
            brickwork(
                s,
                BRICK,
                f.moved(0.0, 0.0, 0.07),
                [-half - 0.07, half + 0.07],
                [low, 29.6],
                0.07,
                &gaps,
            );
        }
        for (at, h) in along(a, b) {
            let u = at - half;
            match h.kind {
                Window(panes, framed) => {
                    let forward = if h.at == [21.85, 85.4] { 0.45 } else { 0.0 };
                    window(s, f, u, h.half, h.y, panes, forward - 0.16);
                    if !framed {
                        soldiers(
                            s,
                            f.moved(0.0, 0.0, forward),
                            [u - h.half - 0.1, u + h.half + 0.1],
                            h.y[1],
                            0.22,
                        );
                    } else if panes[0] == 3 {
                        stone(s, f, u, h.half, h.y, 0.24, true);
                    } else {
                        slab(
                            s,
                            STONE,
                            f,
                            [u - h.half - 0.1, u + h.half + 0.1],
                            [h.y[1] - 0.012, h.y[1] + 0.28],
                            [-0.02, 0.05],
                        );
                        slab(
                            s,
                            STONE,
                            f,
                            [u - h.half - 0.06, u + h.half + 0.06],
                            [h.y[0] - 0.12, h.y[0] + 0.012],
                            [-0.02, 0.07],
                        );
                    }
                }
                Arch => arched(s, f, u, h),
                Porch => stone(s, f, u, h.half, h.y, 0.26, false),
                Glazed => {
                    for x in [-1.0, 1.0] {
                        window(s, f, u + x * 1.225, 0.275, [h.y[0], FLOOR + 2.2], [1, 2], -0.15);
                    }
                    window(s, f, u, h.half, [FLOOR + 2.2, h.y[1]], [3, 1], -0.15);
                }
                Open => {}
            }
        }
    }
    let cream = C(0xd9d3bf);
    let grey = C(0x9da0a1);
    let white = C(0xe9e8e2);
    painted(
        s,
        HALL,
        &[(grey, GROUND, 31.3), (white, 31.3, 31.65), (cream, 31.65, 37.85)],
        &[0, 1, 3],
    );
    painted(s, HALL, &[(cream, FLOOR, 37.85)], &[2]);
    painted(s, SEAT, &[(cream, FLOOR, 35.3)], &[1, 2, 3]);
    for room in [
        [-6.7, 78.2, -0.4, 87.8],
        [-0.1, 78.2, 6.4, 87.8],
        [-6.7, 66.3, 3.3, 75.2],
        [3.6, 66.3, 6.4, 75.5],
        [-6.7, 75.5, 3.6, 77.9],
        [-6.7, 75.5, 6.4, 77.9],
    ]
    .into_iter()
    .zip([
        &[0, 1, 2, 3][..],
        &[0, 1, 2, 3],
        &[0, 1, 2, 3],
        &[1, 2, 3],
        &[2, 3],
        &[0, 1],
    ]) {
        // The two passages meet, so the last three have only the sides that are walls.
        painted(
            s,
            room.0,
            &[(white, GROUND + 1.1, 34.3), (C(0x8fa3bd), GROUND, GROUND + 1.1)],
            room.1,
        );
    }
    painted(s, KITCHEN, &[(white, FLOOR, 34.3)], &[0, 1, 2, 3]);
    painted(s, WASH, &[(white, FLOOR, 34.3)], &[0, 1, 2, 3]);
    // Where the outer wall stands further in than the wall of the gym.
    painted(
        s,
        [-0.1, 85.4, 6.1, 87.8],
        &[(white, GROUND + 1.1, 34.3), (C(0x8fa3bd), GROUND, GROUND + 1.1)],
        &[1],
    );
    painted(s, [37.1, 85.4, 46.8, 87.0], &[(white, GROUND, 35.1)], &[3]);
    for room in [[36.8, 63.15, 46.8, 67.9], [36.8, 80.7, 46.8, 87.0]] {
        painted(s, room, &[(white, GROUND, 35.1)], &[0, 1, 2, 3]);
    }
    painted(
        s,
        [36.8, 68.2, 46.8, 80.4],
        &[(C(0x35383a), STAGE, 35.1)],
        &[0, 1, 2, 3],
    );
}

/// A band of bricks that stand upright.
pub fn soldiers(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: f32, tall: f32) {
    slab(s, C(0xb06d50), f, [a, b], [y - 0.01, y + tall], [-0.02, 0.012]);
    for i in 1..((b - a) / 0.1) as usize {
        let u = a + 0.1 * i as f32;
        slab(s, C(0x9a583f), f, [u - 0.008, u + 0.008], [y, y + tall], [-0.02, 0.016]);
    }
}

/// The brick over the curve of an arch, in the corners of its square opening.
pub fn spandrels(s: &mut Scene, f: Face, gap: &Gap, thick: f32) {
    for w in gap.head(0.0).windows(2).filter(|w| w[1][0] - w[0][0] > 0.002) {
        prism(
            s,
            BRICK,
            f,
            &[w[0], w[1], [w[1][0], gap.top() + 0.01], [w[0][0], gap.top() + 0.01]],
            [-thick, 0.0],
        );
    }
}

fn arched(s: &mut Scene, f: Face, u: f32, h: &Hole) {
    let gap = Gap::new(u, h.half, h.y, h.half);
    spandrels(s, f, &gap, THICK);
    // The stone goes a little over the edge of the opening.
    band(s, STONE, f, &gap.head(-0.012), &gap.head(0.42), [-0.06, 0.09]);
    band(
        s,
        STONE,
        f,
        &gap.head(-0.012),
        &gap.head(0.35),
        [-THICK - 0.06, -THICK + 0.01],
    );
    for x in [
        [u - h.half - 0.42, u - h.half + 0.012],
        [u + h.half - 0.012, u + h.half + 0.42],
    ] {
        slab(s, STONE, f, x, [FLOOR - 0.2, gap.spring], [-0.02, 0.09]);
    }
    let shape: Vec<_> = gap
        .head(0.0)
        .into_iter()
        .chain([[u + h.half, h.y[0]], [u - h.half, h.y[0]]])
        .collect();
    prism(s, M(Mat::ClearGlass), f, &shape, [-0.17, -0.15]);
    let back = Face {
        out: -f.out,
        right: -f.right,
        ..f
    };
    let mirrored: Vec<_> = shape.iter().map(|&[x, y]| [-x, y]).collect();
    poly(s, M(Mat::ClearGlass), back, &mirrored, 0.171);
    for i in 0..=4 {
        let x = (u - h.half + 0.75 * i as f32).clamp(u - h.half + 0.035, u + h.half - 0.035);
        slab(
            s,
            FRAME,
            f,
            [x - 0.03, x + 0.03],
            [h.y[0], gap.height(x)],
            [-0.21, -0.11],
        );
    }
    for i in 0..4 {
        let y = h.y[0] + 0.03 + 0.85 * i as f32;
        let wide = if y > gap.spring {
            (h.half * h.half - (y - gap.spring).powi(2)).max(0.0).sqrt()
        } else {
            h.half
        };
        slab(
            s,
            FRAME,
            f,
            [u - wide, u + wide],
            [y - 0.03, y + 0.03],
            [-0.205, -0.115],
        );
    }
}
