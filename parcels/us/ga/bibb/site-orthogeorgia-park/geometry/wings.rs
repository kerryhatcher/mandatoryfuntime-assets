//! The level behind the rows on both arms: its walls and rails, the covered walks, the blocks with the restrooms, the steps down to
//! Adams Street, and the offices behind the home dugout, under the eastern arm.

use super::*;

const BRICK: Mat = Mat::RedBrick;
const CAP: Mat = Mat::Stone;
const DARK: Ink = C(0x3b4147);
/// The covered walks along the arms, and the piers that carry their roofs.
const WALK: [f32; 2] = [-6.0, 12.94];
const PIERS: [f32; 5] = [-5.7, -1.1, 3.5, 8.1, 12.6];
/// The roof over them: where it starts and ends away from the field, and its heights there.
const ROOF: [[f32; 2]; 2] = [[21.0, 38.2], [24.95, 37.5]];
/// The outer edge of the level.
const EDGE: f32 = 24.9;

/// The restrooms: two rooms with a door each to the seats, under one slope of roof.
const BLOCK: Home = Home {
    at: [0.0; 3],
    floor: LEVEL + 0.03,
    coat: Coat {
        wall: C(0x8c4a3a),
        boards: None,
        base: C(0x8c4a3a),
        trim: C(0xcfc6b2),
        shutter: C(0x2a2d30),
        roof: DARK,
        door: C(0x3a3f43),
    },
    parts: &[Part::new(
        [-4.3, 0.0, 4.3, 4.2],
        2.92,
        0.12,
        Crown::Shed(On::Front(0.0), 3.6),
    )],
    walls: &[
        (On::Front(0.0), &[hole(Kind::Door, &[-1.0, 1.0], 0.47, [0.0, 2.15])]),
        (On::Back(4.2), &[hole(Kind::Louvre, &[-2.4, 2.4], 0.4, [1.9, 2.5])]),
    ],
    skins: &[Skin(On::Back(4.2), [-4.3, 4.3], [0.95, 1.12], 0.05, C(0xcfc6b2))],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [-1.85, 1.6],
            text: "WOMEN",
            dot: 0.018,
            mat: Mat::Trim,
            board: Plank::Flat(0.33, 0.24, C(0x22262a)),
        },
        Plate {
            on: On::Front(0.0),
            at: [1.85, 1.6],
            text: "MEN",
            dot: 0.018,
            mat: Mat::Trim,
            board: Plank::Flat(0.33, 0.24, C(0x22262a)),
        },
    ],
    ..Home::EMPTY
};
const BLOCK_ROOMS: Envelope = Envelope {
    name: "ballpark_restrooms",
    storeys: &[[0.0, 2.6]],
    trim: C(0x9a9f9d),
    rooms: &[
        Section {
            level: 0,
            plan: [-4.3, 0.0, 0.0, 4.2],
        },
        Section {
            level: 0,
            plan: [0.0, 0.0, 4.3, 4.2],
        },
    ],
};
/// Each has a name of its own, as its doors are named after it.
static EAST_ROOMS: Envelope = Envelope {
    name: "ballpark_restrooms_east",
    ..BLOCK_ROOMS
};
static WEST_ROOMS: Envelope = Envelope {
    name: "ballpark_restrooms_west",
    ..BLOCK_ROOMS
};
pub static EAST: Home = Home {
    at: [-1299.722, 2192.574, 17.75],
    envelope: Some(&EAST_ROOMS),
    ..BLOCK
};
pub static WEST: Home = Home {
    at: [-1347.875, 2217.375, -72.25],
    envelope: Some(&WEST_ROOMS),
    ..BLOCK
};

/// The offices of the home team: `u` runs along the arm from 22 m, and `v` in from the back of the dugout.
pub static OFFICE: Home = Home {
    at: [-1296.342, 2197.435, 17.75],
    floor: stand::PIT + 0.03,
    coat: Coat {
        wall: C(0x9b9a95),
        boards: None,
        base: C(0x9b9a95),
        trim: C(0x6b7074),
        shutter: C(0x2a2d30),
        roof: DARK,
        door: C(0x3a3f43),
    },
    parts: &[Part::new([0.4, 0.0, 8.6, 7.2], 4.08, 0.0, Crown::Bare)],
    walls: &[(On::Front(0.0), &[hole(Kind::Door, &[2.0], 0.47, [0.0, 2.15])])],
    envelope: Some(&Envelope {
        name: "home_dugout",
        storeys: &[[0.0, 2.9]],
        trim: C(0x3a3f43),
        rooms: &[
            Section {
                level: 0,
                plan: [0.4, 0.0, 3.6, 7.2],
            },
            Section {
                level: 0,
                plan: [3.6, 0.0, 8.6, 3.5],
            },
            Section {
                level: 0,
                plan: [3.6, 3.5, 8.6, 7.2],
            },
        ],
    }),
    ..Home::EMPTY
};

fn wall(m: &mut Model, a: Vec2, b: Vec2, [low, high]: [f32; 2]) {
    let long = (b - a).normalize() * 0.15;
    m.solid(BRICK, Model::band(a - long, b + long, 0.3), low, high);
    m.solid(CAP, Model::band(a - long * 1.3, b + long * 1.3, 0.4), high, high + 0.09);
}

/// The steps from the western level down to the pavement: along the arm, and away from the field.
const STEPS: [f32; 3] = [25.0, 30.6, 25.85];
/// Where the fence between the front building and the arms runs.
fn corner(s: f32) -> [Vec2; 2] {
    [at(s * 10.45, -23.9), arm(s, -7.6, EDGE)]
}

pub fn build(m: &mut Model) {
    // Before the front building, and along both arms.
    m.floor(
        plan(&[[-7.9, -16.6], [-8.7, -18.32], [8.7, -18.32], [7.9, -16.6]]),
        LEVEL,
        0.2,
        Mat::Concrete,
        Mat::PaintGrey,
    );
    for s in [-1.0, 1.0] {
        let far = end(s);
        m.floor(
            plan(&[
                [s * 7.86, -16.6],
                [s * 8.66, -18.32],
                [s * 10.46, -18.32],
                [s * 10.46, -14.08],
            ]),
            LEVEL,
            0.2,
            Mat::Concrete,
            Mat::PaintGrey,
        );
        let edge = |t: f32, w: f32| arm(s, t, w);
        m.floor(
            turned(vec![
                at(s * 10.42, -14.14),
                at(s * 10.42, -23.95),
                edge(-7.6, 24.95),
                edge(far, 24.8),
                edge(far, 17.38),
            ]),
            LEVEL,
            0.2,
            Mat::Concrete,
            Mat::PaintGrey,
        );
        // The wall along the street: with a rail on it under the roof, and a rail alone round the open deck.
        wall(m, edge(-7.6, EDGE), edge(12.75, EDGE), [31.6, LEVEL + 0.55]);
        m.edge(edge(-7.6, EDGE), edge(12.75, EDGE), 0.12, LEVEL + 0.5, LEVEL + 1.05);
        for [a, b] in decks(s) {
            wall(m, edge(a, EDGE), edge(b, EDGE), [31.4, LEVEL + 0.02]);
            m.edge(edge(a, EDGE), edge(b, EDGE), 0.12, LEVEL, LEVEL + 1.1);
        }
        wall(m, edge(far - 0.15, 17.45), edge(far - 0.15, EDGE), [30.0, LEVEL + 0.02]);
        m.edge(
            edge(far - 0.15, 17.45),
            edge(far - 0.15, EDGE),
            0.12,
            LEVEL,
            LEVEL + 1.1,
        );
        // Brick piers under both edges of the roof.
        for t in PIERS {
            for (w, top) in [(21.4, 38.0), (EDGE, 37.38)] {
                let p = |dt: f32, half: f32| Model::band(edge(t + dt - half, w), edge(t + dt + half, w), half * 2.0);
                m.solid(BRICK, p(0.0, 0.24), LEVEL - 0.1, LEVEL + 1.3);
                m.solid(CAP, p(0.0, 0.29), LEVEL + 1.3, LEVEL + 1.4);
                m.solid(Mat::Charcoal, p(0.0, 0.08), LEVEL + 1.4, top);
            }
        }
        // The end wall of the restrooms goes up over the roofs.
        m.solid(BRICK, strip(s, [21.62, 22.2], [20.9, 25.3]), 31.4, 38.1);
        m.solid(CAP, strip(s, [21.56, 22.26], [20.84, 25.36]), 38.1, 38.22);
        m.solid(BRICK, strip(s, [21.62, 22.2], [22.1, 24.1]), 38.22, 38.6);
        m.solid(CAP, strip(s, [21.56, 22.26], [22.04, 24.16]), 38.6, 38.72);
        m.show(Mat::Charcoal, strip(s, [13.4, 21.4], [19.6, 20.97]), 37.5, 37.66);
        // High tables with stools under the roof.
        for t in TABLES {
            let p = edge(t, 23.6);
            m.solid(Mat::Charcoal, outdoors::round(p, 0.05, 8), LEVEL, LEVEL + 1.02);
            m.solid(Mat::Steel, outdoors::round(p, 0.38, 14), LEVEL + 1.02, LEVEL + 1.07);
            for dt in [-0.72, 0.72] {
                m.solid(
                    Mat::Orange,
                    outdoors::round(edge(t + dt, 23.6), 0.18, 10),
                    LEVEL + 0.68,
                    LEVEL + 0.76,
                );
                m.edge(
                    edge(t + dt - 0.1, 23.6),
                    edge(t + dt + 0.1, 23.6),
                    0.2,
                    LEVEL,
                    LEVEL + 0.7,
                );
                m.show(
                    Mat::Charcoal,
                    outdoors::round(edge(t + dt, 23.6), 0.04, 6),
                    LEVEL,
                    LEVEL + 0.68,
                );
            }
        }
        // The iron fence at the corner of the front building.
        let [a, b] = corner(s);
        m.edge(a, b, 0.1, LEVEL - 0.6, LEVEL + 1.9);
    }
    // The steps down to Adams Street, with a wall at their outer side.
    let [head, foot, w] = STEPS;
    m.floor(
        strip(-1.0, [23.5, head + 0.05], [24.75, 26.6]),
        LEVEL,
        0.2,
        Mat::Concrete,
        Mat::PaintGrey,
    );
    let low = crate::map::ground(arm(-1.0, foot, w));
    outdoors::steps(
        m,
        arm(-1.0, foot, w),
        arm(-1.0, head, w),
        1.3,
        [low, LEVEL],
        Mat::Concrete,
    );
    wall(m, arm(-1.0, 23.45, 26.6), arm(-1.0, head, 26.6), [31.4, LEVEL + 0.9]);
    wall(m, arm(-1.0, 23.45, 25.25), arm(-1.0, 23.45, 26.6), [31.4, LEVEL + 0.9]);
    for w in [26.6, 25.14] {
        for i in 0..6 {
            let t = |i: usize| head + (foot - head) * i as f32 / 6.0;
            let y = LEVEL + (low - LEVEL) * i as f32 / 6.0;
            m.solid(
                BRICK,
                strip(-1.0, [t(i), t(i + 1)], [w - 0.11, w + 0.11]),
                low - 0.5,
                y + 0.12,
            );
            m.edge(arm(-1.0, t(i), w), arm(-1.0, t(i + 1), w), 0.12, low - 0.3, y + 1.0);
        }
    }
    // The machine by the mast at the eastern block.
    let p = arm(1.0, 11.0, 26.2);
    let y = crate::map::ground(p);
    m.solid(
        Mat::Concrete,
        Model::band(p - along(1.0) * 0.6, p + along(1.0) * 0.6, 1.2),
        y - 0.3,
        y + 0.1,
    );
    m.solid(
        Mat::Putty,
        Model::band(p - along(1.0) * 0.45, p + along(1.0) * 0.45, 0.9),
        y + 0.1,
        y + 1.0,
    );
}

const TABLES: [f32; 4] = [-3.4, 1.2, 5.8, 10.3];

/// The pieces of the street wall round the open deck. The western one has a way down.
fn decks(s: f32) -> Vec<[f32; 2]> {
    if s > 0.0 {
        vec![[22.35, end(s) - 0.15]]
    } else {
        vec![[22.35, 23.45], [25.0, end(s) - 0.15]]
    }
}

pub fn draw(s: &mut Scene) {
    for side in [-1.0, 1.0] {
        let [[w0, y0], [w1, y1]] = ROOF;
        let p = |t: f32, w: f32, dy: f32| lift(arm(side, t, w), y0 + (y1 - y0) * (w - w0) / (w1 - w0) + dy);
        let [a, b] = WALK;
        for (dy, paint, up) in [(0.0, C(0x565d64), 1.0), (-0.12, C(0x74797c), -1.0)] {
            let corners = [p(a, w0, dy), p(b, w0, dy), p(b, w1, dy), p(a, w1, dy)];
            sheet3(s, paint, &corners, corners[0] + Vec3::Y * 1000.0 * up);
        }
        for (q, r) in [
            (p(a, w0, -0.06), p(b, w0, -0.06)),
            (p(a, w1, -0.06), p(b, w1, -0.06)),
            (p(a, w0, -0.06), p(a, w1, -0.06)),
            (p(b, w0, -0.06), p(b, w1, -0.06)),
        ] {
            beam(s, M(Mat::Charcoal), q, r, 0.2, 0.06);
        }
        for t in PIERS {
            beam(
                s,
                M(Mat::Charcoal),
                p(t, w0 + 0.1, -0.22),
                p(t, w1 - 0.1, -0.22),
                0.18,
                0.1,
            );
        }
        for i in 0..36 {
            let t = a + (b - a) * (i as f32 + 0.5) / 36.0;
            beam(s, C(0x454b51), p(t, w0, 0.02), p(t, w1, 0.02), 0.04, 0.03);
        }
        for t in [-3.4, 1.2, 5.8, 10.3] {
            let q = p(t, 22.9, -0.2);
            drum(s, C(0xf4e9c8), [q.x, q.z], (q.y - 0.12, 0.15), (q.y, 0.15), 10, 0.0);
        }
        iron(
            s,
            arm(side, -7.5, EDGE),
            arm(side, 12.7, EDGE),
            [LEVEL + 0.64, LEVEL + 1.1],
        );
        for [a, b] in decks(side) {
            stand::rail(s, arm(side, a, EDGE), arm(side, b, EDGE), [LEVEL + 0.1; 2]);
        }
        let far = end(side) - 0.15;
        stand::rail(s, arm(side, far, 17.45), arm(side, far, EDGE), [LEVEL + 0.1; 2]);
        let [a, b] = corner(side);
        iron(s, a, b, [LEVEL, LEVEL + 1.85]);
    }
    let [head, foot, _] = STEPS;
    let low = crate::map::ground(arm(-1.0, foot, STEPS[2]));
    for w in [26.6, 25.14] {
        stand::rail(s, arm(-1.0, foot, w), arm(-1.0, head, w), [low, LEVEL]);
    }
}

/// A fence of thin iron bars between two rails.
pub fn iron(s: &mut Scene, a: Vec2, b: Vec2, [low, high]: [f32; 2]) {
    let paint = C(0x17191b);
    for y in [low + 0.06, high - 0.04] {
        beam(s, paint, lift(a, y), lift(b, y), 0.045, 0.035);
    }
    let count = (a.distance(b) / 0.14).round().max(1.0) as usize;
    for i in 0..=count {
        let p = a.lerp(b, i as f32 / count as f32);
        let thick = if i % 14 == 0 { 0.05 } else { 0.02 };
        beam(s, paint, lift(p, low), lift(p, high), thick, thick);
    }
}
