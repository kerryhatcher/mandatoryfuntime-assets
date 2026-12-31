// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The winding stair from the brick walk up to Washington Avenue, in four flights between walls of rubble, and the long
//! concrete stair at the east end. The ground is cut away under both, so their steps are floors.

use super::{
    stonework::{Rubble, STONES},
    *,
};
use crate::outdoors::{rect, steps};

/// A flight: its foot and head with their heights, how wide it is, and how many of its steps are brick, then concrete.
struct Flight(Vec2, f32, Vec2, f32, f32, [usize; 2]);

/// The heights of the landings.
const FIRST: f32 = 27.2;
const SECOND: f32 = 28.5;
const THIRD: f32 = 29.9;
const STREET: f32 = 31.9;

const FLIGHTS: [Flight; 4] = [
    Flight(
        vec2(-823.5, 414.4),
        25.95,
        vec2(-823.5, 417.7),
        FIRST,
        1.8,
        [7, 0],
    ),
    Flight(
        vec2(-824.5, 418.55),
        FIRST,
        vec2(-827.3, 418.55),
        SECOND,
        1.6,
        [7, 2],
    ),
    Flight(
        vec2(-828.1, 419.5),
        SECOND,
        vec2(-828.1, 422.0),
        THIRD,
        1.6,
        [0, 8],
    ),
    Flight(
        vec2(-830.75, 423.6),
        THIRD,
        vec2(-830.75, 426.4),
        STREET,
        1.5,
        [12, 0],
    ),
];
/// The landings between them, as `[x0, z0, x1, z1]`.
const LANDINGS: [([f32; 4], f32); 3] = [
    ([-824.5, 417.7, -822.6, 419.4], FIRST),
    ([-829.0, 417.75, -827.3, 419.5], SECOND),
    ([-832.1, 422.0, -827.2, 423.6], THIRD),
];
/// Flat stones to sit on, in the corners of the highest landing.
const SEATS: [[f32; 4]; 2] = [
    [-832.1, 422.05, -831.55, 422.6],
    [-827.75, 423.1, -827.2, 423.6],
];

/// Where a player stands on the way up, and how high.

/// The ground that is cut away.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let flights = FLIGHTS
        .iter()
        .map(|f| (wound(Model::band(f.0, f.2, f.4 + 0.1)), f.1 - 0.35));
    let landings = LANDINGS
        .iter()
        .map(|(plan, y)| (wound(rect(*plan)), y - 0.35));
    flights
        .chain(landings)
        .chain(LONG.iter().map(|&(foot, head)| {
            (
                wound(Model::band(foot, head, 1.7)),
                map::ground(foot) - 0.35,
            )
        }))
        .collect()
}

/// The rubble walls beside the flights: places with the height of the top there, and the height of the foot.
pub const WALLS: &[Rubble] = &[
    Rubble(&[[-824.55, 414.2, 26.4], [-824.55, 417.55, 27.8]], 25.4),
    // Round the second landing, where the wall turns with it.
    Rubble(
        &[
            [-824.55, 417.55, 28.0],
            [-827.2, 417.55, 29.3],
            [-828.6, 417.6, 29.35],
            [-829.15, 418.2, 29.35],
            [-829.15, 419.5, 29.35],
            [-829.1, 421.8, 30.7],
        ],
        26.2,
    ),
    Rubble(
        &[
            [-822.45, 414.2, 26.4],
            [-822.45, 417.6, 27.9],
            [-822.4, 419.5, 29.0],
        ],
        25.4,
    ),
    Rubble(&[[-827.1, 419.6, 29.4], [-827.1, 421.8, 30.7]], 28.0),
    Rubble(
        &[
            [-827.0, 421.8, 30.7],
            [-827.0, 423.75, 31.1],
            [-829.8, 423.8, 31.4],
            [-829.8, 426.5, 32.4],
        ],
        29.3,
    ),
    Rubble(
        &[
            [-829.1, 421.8, 30.7],
            [-832.3, 421.8, 30.7],
            [-832.3, 423.7, 31.0],
            [-831.7, 423.8, 31.1],
            [-831.7, 426.5, 32.4],
        ],
        28.0,
    ),
];

/// The long stair at the east end, along the wall of 1083 Washington: feet and heads. The ground gives the heights.
pub const LONG: [(Vec2, Vec2); 2] = [
    (vec2(-786.4, 399.6), vec2(-785.4, 403.0)),
    (vec2(-781.78, 413.55), vec2(-779.78, 420.88)),
];

pub fn build(m: &mut Model) {
    for Flight(foot, low, head, high, wide, [brick, concrete]) in &FLIGHTS {
        let share = *brick as f32 / (brick + concrete) as f32;
        let (turn, middle) = (foot.lerp(*head, share), low + (high - low) * share);
        if *brick > 0 {
            steps(m, *foot, turn, *wide, [*low, middle], Mat::RealPaving);
        }
        if *concrete > 0 {
            steps(m, turn, *head, *wide, [middle, *high], Mat::RealConcrete);
        }
    }
    for (plan, y) in LANDINGS {
        m.floor(rect(plan), y, 0.3, Mat::RealConcrete, Mat::RealConcrete);
    }
    for plan in SEATS {
        m.solid(Mat::RealRubble, rect(plan), THIRD - 0.1, THIRD + 0.42);
    }
    // The water passes under the third flight.
    for x in [-829.36, -826.88] {
        m.show(
            Mat::Charcoal,
            rect([x - 0.02, 420.2, x + 0.02, 421.1]),
            28.2,
            28.85,
        );
    }
    m.group("long-stairs");
    for (foot, head) in LONG {
        let (low, high) = (map::ground(foot), map::ground(head));
        steps(m, foot, head, 1.4, [low, high], Mat::RealConcrete);
        // A string of concrete at each side, and a pipe for a rail on the west.
        let side = (head - foot).normalize().perp();
        for by in [-0.78, 0.78] {
            m.ramp(
                foot + side * by,
                head + side * by,
                0.16,
                low + 0.16,
                high + 0.16,
                0.7,
                Mat::RealConcrete,
                Mat::RealConcrete,
            );
        }
        let [a, b] = west_rail(foot, head);
        let step = (high - low) / 24.0;
        for i in 0..24 {
            let y = low + 0.05 + step * (i + 1) as f32;
            m.edge(
                a.lerp(b, i as f32 / 24.0),
                a.lerp(b, (i + 1) as f32 / 24.0),
                0.05,
                y + 0.87 - step.abs(),
                y + 0.92,
            );
        }
        for t in [0.01, 0.25, 0.5, 0.75, 0.99] {
            let at = a.lerp(b, t);
            let y = low + (high - low) * t;
            m.show(
                Mat::BrownShingle,
                outdoors::post_plan(at, 0.021),
                y + 0.1,
                y + 0.945,
            );
        }
    }
}

fn west_rail(foot: Vec2, head: Vec2) -> [Vec2; 2] {
    let west = (head - foot).normalize().perp() * 0.78;
    [foot + west, head + west]
}

pub(super) fn pipe(s: &mut Scene, foot: Vec2, head: Vec2) {
    let [a, b] = west_rail(foot, head);
    let (from, to) = (
        Vec3::new(a.x, map::ground(foot) + 0.945, a.y),
        Vec3::new(b.x, map::ground(head) + 0.945, b.y),
    );
    let along = (to - from).normalize();
    let side = along.cross(Vec3::Y).normalize();
    let normal = |i: usize| {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        side * cos + along.cross(side) * sin
    };
    let iron = s.mat(Mat::BrownShingle);
    for i in 0..8 {
        let (p, q) = (normal(i) * 0.026, normal(i + 1) * 0.026);
        iron.quad([from + p, from + q, to + q, to + p], (p + q).normalize());
        iron.triangle([from, from + p, from + q], -along);
        iron.triangle([to, to + p, to + q], along);
    }
}

/// The nose of each brick step is a row of bricks on edge, of which none lies quite like the next.
pub fn draw(s: &mut Scene) {
    s.group("long-stairs");
    for (foot, head) in LONG {
        pipe(s, foot, head);
    }
    s.group("winding-stairs");
    for Flight(foot, low, head, high, wide, [brick, concrete]) in &FLIGHTS {
        let count = brick + concrete;
        let (along, deep) = (
            (*head - *foot).normalize(),
            foot.distance(*head) / count as f32,
        );
        let side = along.perp();
        for i in 0..*brick {
            let y = low + (high - low) * (i + 1) as f32 / count as f32;
            stonework::nose(
                s,
                *foot + along * (i as f32 * deep + 0.09),
                y,
                along,
                side,
                *wide,
            );
        }
    }
    s.group("landing-seats");
    // Rough stones over the seats.
    for [x0, z0, x1, z1] in SEATS {
        let seed = seed(s);
        s.real(Mat::RealRock, STONES[0], Vec2::X, |batch| {
            rough::stone(
                batch,
                Vec3::new((x0 + x1) / 2.0, THIRD + 0.4, (z0 + z1) / 2.0),
                Vec3::new((x1 - x0) * 0.72, 0.1, (z1 - z0) * 0.72),
                seed,
            )
        });
    }
}
