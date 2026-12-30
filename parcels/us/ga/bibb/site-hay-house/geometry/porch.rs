//! The porch across the front, which swells into a half circle at the door, and the curved marble stair up to it.

use super::walls::arched;
use super::*;

const PORCH: [f32; 4] = [-575.7, 45.1, -558.4, 47.5];
/// The middle of the round part, how far out it goes, and how far out the stair does.
const MIDDLE: Vec2 = Vec2::new(-567.05, 45.9);
const ROUND: f32 = 3.0;
const STAIR: f32 = 6.3;
/// How far round the stair goes on each side of straight ahead.
const SPREAD: f32 = 0.88;
const RISERS: usize = 13;
/// The top of the wine cellar under the steps.
const VAULT: f32 = 20.61;
/// The underside of the beam that the columns hold, and the balcony over it.
const BEAM: f32 = 26.45;
const DECK: f32 = 27.65;

/// The place `r` out from the middle, `turn` radians round from straight ahead.
fn ahead(r: f32, turn: f32) -> Vec2 {
    MIDDLE + Vec2::new(turn.sin(), -turn.cos()) * r
}

fn sector(r: f32) -> Vec<[f32; 2]> {
    [MIDDLE]
        .into_iter()
        .chain((0..=14).map(|i| ahead(r, SPREAD * (i as f32 / 7.0 - 1.0))))
        .map(Into::into)
        .collect()
}

fn ground() -> f32 {
    map::ground(ahead(STAIR + 0.2, 0.0))
}

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(rect(PORCH), FLOOR, 0.1, Mat::Concrete, Mat::Concrete);
    m.floor(
        round(MIDDLE, ROUND, 24),
        FLOOR - 0.005,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The passage under the porch and the wine cellar under the steps are hollow.
    m.show(Mat::Concrete, round(MIDDLE, ROUND - 0.08, 24), VAULT, FLOOR - 0.11);
    for way in [-1.0, 1.0] {
        for [a, b] in [[0.62, 1.1], [1.08, FRAC_PI_2]] {
            m.show(
                Mat::Concrete,
                [
                    (1.55, a),
                    (ROUND - 0.08, a),
                    (ROUND - 0.08, (a + b) / 2.0),
                    (ROUND - 0.08, b),
                    (1.55, b),
                ]
                .map(|(r, turn)| ahead(r, way * turn).min(vec2(f32::MAX, 45.68)).into())
                .to_vec(),
                FOOT,
                VAULT + 0.02,
            );
        }
        m.edge(
            vec2(MIDDLE.x + way * 0.6, PORCH[1] + 0.3),
            vec2(MIDDLE.x + way * 8.55, PORCH[1] + 0.3),
            0.4,
            FOOT,
            FLOOR - 0.12,
        );
    }
    let low = ground();
    let rise = (FLOOR - low) / RISERS as f32;
    for i in 1..RISERS {
        let r = STAIR - (i - 1) as f32 * (STAIR - ROUND) / (RISERS - 1) as f32;
        let y = low + rise * i as f32;
        m.floor(sector(r), y, 0.06, Mat::Concrete, Mat::Concrete);
        m.show(Mat::Concrete, sector(r - 0.03), VAULT + 0.01, y - 0.07);
        if r > 5.9 {
            // Only the rim goes down to the ground: the wine cellar is behind it.
            for k in 0..14 {
                let [a, b] = [k, k + 1].map(|k| SPREAD * (k as f32 / 7.0 - 1.0));
                m.show(
                    Mat::Concrete,
                    [(5.6, a), (r - 0.03, a), (r - 0.03, b), (5.6, b)]
                        .map(|(r, turn)| ahead(r, turn).into())
                        .to_vec(),
                    low - 0.35,
                    VAULT + 0.02,
                );
            }
        }
    }
    m
});

/// Where the columns stand on the straight edge, and on the curve.
fn columns() -> impl Iterator<Item = Vec2> {
    let straight = [-8.3, -5.1, -2.75, 2.75, 5.1, 8.3].map(|u| Vec2::new(MIDDLE.x + u, PORCH[1] + 0.3));
    straight
        .into_iter()
        .chain([-0.52, 0.52].map(|turn| ahead(ROUND - 0.3, turn)))
}

/// A column with leaves at its head, on a square foot.
fn column(s: &mut Scene, p: Vec2) {
    let at = [p.x, p.y];
    cube(
        s,
        WHITE,
        [p.x - 0.27, p.x + 0.27],
        [FLOOR - 0.02, FLOOR + 0.98],
        [p.y - 0.27, p.y + 0.27],
    );
    cube(
        s,
        WHITE,
        [p.x - 0.32, p.x + 0.32],
        [FLOOR + 0.98, FLOOR + 1.08],
        [p.y - 0.32, p.y + 0.32],
    );
    lathe(
        s,
        WHITE,
        at,
        &[
            (FLOOR + 1.08, 0.24),
            (FLOOR + 1.2, 0.24),
            (FLOOR + 1.25, 0.18),
            (BEAM - 0.45, 0.15),
            (BEAM - 0.44, 0.2),
            (BEAM - 0.38, 0.16),
            (BEAM - 0.1, 0.27),
        ],
        12,
        0.0,
    );
    cube(
        s,
        WHITE,
        [p.x - 0.28, p.x + 0.28],
        [BEAM - 0.1, BEAM + 0.02],
        [p.y - 0.28, p.y + 0.28],
    );
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = PORCH;
    let (left, right) = (ahead(ROUND, -SPREAD), ahead(ROUND, SPREAD));
    for p in columns() {
        column(s, p);
    }
    // The stone foot, with a sunk panel on each side of the stair.
    let (f, half) = side(PORCH, Vec3::NEG_Z);
    for x in [[x0, MIDDLE.x - 0.6], [MIDDLE.x + 0.6, x1]] {
        cube(s, STONE, x, [FOOT, FLOOR - 0.35], [z0 + 0.05, 45.33]);
    }
    // Behind its front runs the passage of the cellar.
    for x in [[x0, -575.32], [-558.78, x1]] {
        cube(s, STONE, x, [FOOT, FLOOR - 0.351], [45.3, z1]);
    }
    cube(
        s,
        STONE,
        [MIDDLE.x - 0.61, MIDDLE.x + 0.61],
        [20.7, FLOOR - 0.36],
        [z0 + 0.05, 45.33],
    );
    cube(s, WHITE, [x0 - 0.05, x1 + 0.05], [FLOOR - 0.35, FLOOR - 0.1], [z0, z1]);
    for way in [-1.0, 1.0] {
        let u = way * (half - 2.2);
        let cut = |w: f32, h: f32| -> Vec<[f32; 2]> {
            [
                [-w, -h * 0.4],
                [-w * 0.8, -h],
                [w * 0.8, -h],
                [w, -h * 0.4],
                [w, h * 0.4],
                [w * 0.8, h],
                [-w * 0.8, h],
                [-w, h * 0.4],
                [-w, -h * 0.4],
            ]
            .iter()
            .map(|[a, b]| [u + a, FLOOR - 1.15 + b])
            .collect()
        };
        band(s, C(0xa2947f), f, &cut(1.2, 0.42), &cut(1.38, 0.56), [-0.05, 0.02]);
    }

    // Rails between the columns.
    let rail = |s: &mut Scene, a: f32, b: f32, v: f32| {
        let (a, b) = ((a - f.at.x) * f.right.x, (b - f.at.x) * f.right.x);
        balustrade(s, f.moved(0.0, 0.0, -0.28), [a.min(b), a.max(b)], v, false);
    };
    rail(s, x0 + 0.5, left.x - 0.3, FLOOR);
    rail(s, right.x + 0.3, x1 - 0.5, FLOOR);
    for (x, out) in [(x0 + 0.2, Vec3::NEG_X), (x1 - 0.2, Vec3::X)] {
        for v in [FLOOR, DECK] {
            balustrade(
                s,
                Face::new(Vec3::new(x, 0.0, (z0 + z1) / 2.0), out),
                [-1.0, 1.0],
                v,
                false,
            );
        }
    }
    let ahead_turn = -FRAC_PI_2;
    for way in [-1.0, 1.0] {
        for (f, half) in curve(
            MIDDLE.into(),
            ROUND - 0.12,
            ahead_turn + way * SPREAD,
            ahead_turn + way * 1.28,
            2,
        ) {
            balustrade(s, f, [-half, half], FLOOR, false);
        }
    }

    // The beam and the balcony over the porch.
    cube(s, WHITE, [x0, x1], [BEAM, BEAM + 0.5], [z0 + 0.05, z0 + 0.6]);
    for x in [x0, x1 - 0.55] {
        cube(s, WHITE, [x, x + 0.55], [BEAM, BEAM + 0.49], [z0 + 0.6, z1]);
    }
    cube(
        s,
        WHITE,
        [x0 - 0.1, x1 + 0.1],
        [BEAM + 0.5, BEAM + 0.85],
        [z0 - 0.1, z1],
    );
    cube(s, WHITE, [x0 - 0.4, x1 + 0.4], [BEAM + 0.85, DECK], [z0 - 0.4, z1]);
    let at = MIDDLE.into();
    lathe(
        s,
        WHITE,
        at,
        &[
            (BEAM + 0.01, 0.01),
            (BEAM + 0.01, ROUND),
            (BEAM + 0.48, ROUND),
            (BEAM + 0.48, ROUND + 0.1),
            (BEAM + 0.83, ROUND + 0.1),
            (BEAM + 0.83, ROUND + 0.4),
            (DECK + 0.01, ROUND + 0.4),
        ],
        32,
        0.0,
    );
    lathe(
        s,
        WHITE,
        at,
        &[
            (BEAM - 0.35, 0.03),
            (BEAM - 0.2, 0.18),
            (BEAM - 0.05, 0.12),
            (BEAM + 0.02, 0.4),
        ],
        12,
        0.0,
    );
    rail(s, x0 + 0.2, left.x - 0.5, DECK);
    rail(s, right.x + 0.5, x1 - 0.2, DECK);
    for x in [x0 + 0.2, -572.1, -562.0, x1 - 0.2] {
        cube(
            s,
            WHITE,
            [x - 0.2, x + 0.2],
            [DECK, DECK + 0.97],
            [z0 + 0.08, z0 + 0.48],
        );
    }
    for (f, half) in curve(at, ROUND + 0.02, ahead_turn - 1.25, ahead_turn + 1.25, 12) {
        balustrade(s, f, [-half, half], DECK, false);
    }
    for u in [-7.0_f32, -4.0, 4.0, 7.0] {
        bracket(
            s,
            side(MAIN, Vec3::NEG_Z).0,
            u - 1.55 * u.signum(),
            [BEAM - 0.7, BEAM + 0.5],
            0.5,
        );
    }

    stair(s);
    door(s);
}

/// The rails that run down each side of the stair to a stone pier.
fn stair(s: &mut Scene) {
    let low = ground();
    let rise = FLOOR - low;
    for way in [-1.0, 1.0] {
        let (a, b) = (ahead(ROUND - 0.1, way * SPREAD), ahead(STAIR, way * SPREAD));
        let along = (b - a).normalize();
        let long = a.distance(b);
        let at = |t: f32, y: f32| {
            let p = a.lerp(b, t);
            Vec3::new(p.x, FLOOR - rise * t + y, p.y)
        };
        let slope = (at(1.0, 0.0) - at(0.0, 0.0)).normalize();
        let side = Vec3::new(-along.y, 0.0, along.x);
        for (y, thick, wide) in [(0.1, 0.24, 0.3), (0.84, 0.14, 0.24)] {
            ink(s, WHITE, |batch| {
                batch.tilted_block(
                    at(0.5, y),
                    slope,
                    slope.cross(side).normalize(),
                    Vec3::new(at(0.0, 0.0).distance(at(1.0, 0.0)), thick, wide),
                )
            });
        }
        let count = (long / 0.3) as usize;
        for i in 0..count {
            let p = at((i as f32 + 0.5) / count as f32, 0.0);
            lathe(
                s,
                WHITE,
                [p.x, p.z],
                &[
                    (p.y + 0.15, 0.06),
                    (p.y + 0.35, 0.09),
                    (p.y + 0.6, 0.04),
                    (p.y + 0.82, 0.06),
                ],
                6,
                0.0,
            );
        }
        for (p, foot, top) in [(a, FLOOR, FLOOR + 1.15), (b, low - 0.7, low + 1.25)] {
            cube(
                s,
                WHITE,
                [p.x - 0.27, p.x + 0.27],
                [foot - 0.01, top],
                [p.y - 0.27, p.y + 0.27],
            );
            cube(
                s,
                WHITE,
                [p.x - 0.35, p.x + 0.35],
                [top, top + 0.13],
                [p.y - 0.35, p.y + 0.35],
            );
        }
        // Ferns on the piers at the top.
        ink(s, M(Mat::DarkLeaf), |batch| {
            batch.tuft(Vec3::new(a.x, FLOOR + 1.6, a.y), Vec3::new(0.42, 0.36, 0.42))
        });
    }
}

/// The double door under a wide round arch, with a lamp before it.
fn door(s: &mut Scene) {
    let (f, _) = side(MAIN, Vec3::NEG_Z);
    let f = f.moved(0.0, FLOOR, 0.0);
    let open = |more: f32| arched(0.0, 1.2 + more, [0.0, 3.35 + more]);
    band(s, WHITE, f, &open(0.0), &open(0.36), [0.0, 0.16]);
    // The fan of wood round the light over the doors, which hang in the wall.
    let wood = C(0x3a2a20);
    band(
        s,
        wood,
        f,
        &arch(0.0, 0.64, 2.5, 0.7, 8),
        &arch(0.0, 1.2, 2.15, 1.2, 8),
        [-0.2, 0.05],
    );
    for way in [-1.0, 1.0] {
        slab(
            s,
            wood,
            f,
            [way * 1.06 - 0.132, way * 1.06 + 0.132],
            [0.02, 2.36],
            [-0.01, 0.12],
        );
    }
    slab(s, wood, f, [-1.18, 1.18], [2.35, 2.52], [-0.01, 0.12]);
    slab(s, WHITE, f, [-0.2, 0.2], [3.3, 3.85], [0.0, 0.24]);
    let lamp = f.p(0.0, 0.0, 1.3);
    let metal =
        |s: &mut Scene, y: f32, size: Vec3| s.mat(Mat::Metal).block(Vec3::new(lamp.x, y, lamp.z), Vec3::X, size);
    metal(s, FLOOR + 3.4, Vec3::new(0.02, 0.4, 0.02));
    metal(s, FLOOR + 3.18, Vec3::new(0.3, 0.05, 0.3));
    s.mat(Mat::SignGlow).block(
        Vec3::new(lamp.x, FLOOR + 2.96, lamp.z),
        Vec3::X,
        Vec3::new(0.24, 0.38, 0.24),
    );
}
