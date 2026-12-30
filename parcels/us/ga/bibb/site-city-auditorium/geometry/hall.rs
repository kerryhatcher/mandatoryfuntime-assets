//! What one can walk on and bump into inside: the round hall with its balcony, the stage, the lobbies and stairs round it, the
//! Green Room, and the lobby with the concessions under it.

use super::*;
use crate::city::world::kit::Model;

/// The middle of the hall, its wall, and how thick that is.
pub(super) const C: Vec2 = Vec2::new(-201.0, 202.6);

/// How far from the middle the wall between the hall and the lobbies is, on its far side.
pub(super) const LOBBY: f32 = 22.7;

pub(super) const LOW: f32 = -3.4;

const SHAFT: f32 = 23.75;

/// The model of the inside, and what is felt there without being drawn by it.
#[derive(Default)]
pub(super) struct Inside {
    pub model: Model,
    pub felt: Vec<Wall>,
}
impl std::ops::Deref for Inside {
    type Target = Model;
    fn deref(&self) -> &Model {
        &self.model
    }
}
impl std::ops::DerefMut for Inside {
    fn deref_mut(&mut self) -> &mut Model {
        &mut self.model
    }
}

/// The place at an angle from the east, clockwise as seen from above, and so far from the middle.
pub(super) fn pol(turn: f32, r: f32) -> Vec2 {
    let (s, c) = turn.to_radians().sin_cos();
    C + vec2(c, s) * r
}
/// A piece of a ring between two angles.
fn sector([a, b]: [f32; 2], [r0, r1]: [f32; 2]) -> Vec<[f32; 2]> {
    [pol(a, r0), pol(b, r0), pol(b, r1), pol(a, r1)]
        .map(Into::into)
        .to_vec()
}

/// A frame for one of the three sides with a lobby: along it from the middle, and out from the middle of the hall.
#[derive(Clone, Copy)]
pub(super) struct Lobby {
    pub along: Vec2,
    pub out: Vec2,
    /// From where to where it goes, and its outer wall.
    pub ends: [f32; 2],
    pub wall: f32,
}
pub(super) const LOBBIES: [Lobby; 3] = [
    // To First Street, then to the north and to the south.
    Lobby {
        along: Vec2::new(0.0, 1.0),
        out: Vec2::new(1.0, 0.0),
        ends: [-14.6, 14.6],
        wall: 25.5,
    },
    Lobby {
        along: Vec2::new(1.0, 0.0),
        out: Vec2::new(0.0, -1.0),
        ends: [-18.9, 14.6],
        wall: 25.5,
    },
    Lobby {
        along: Vec2::new(1.0, 0.0),
        out: Vec2::new(0.0, 1.0),
        ends: [-15.0, 14.6],
        wall: 25.85,
    },
];
impl Lobby {
    pub fn at(&self, a: f32, b: f32) -> Vec2 {
        C + self.along * a + self.out * b
    }
}
/// How far along a lobby its doors to the hall are.
pub(super) const HALL_DOORS: [f32; 3] = [-4.45, 0.0, 4.45];
/// Half of a pair of doors.
pub(super) const PAIR: f32 = 0.93;
/// The openings in the outer wall that have doors that open: the edge of `PLAN`, and which arch from its left.
pub(super) const STREET_DOORS: [(usize, usize); 6] = [
    (EAST_EDGE, 3),
    (EAST_EDGE, 4),
    (EAST_EDGE, 5),
    (NORTH_EDGE, 4),
    (SOUTH_EDGE, 4),
    (12, 0),
];

/// The outline of the lobby under the hall: a straight wall with the counter, and the curve of the hall.
pub(super) fn low_plan() -> Vec<[f32; 2]> {
    let mut plan = vec![(C + vec2(5.0, 18.35)).into(), (C + vec2(5.0, -18.35)).into()];
    plan.extend([-61.0, -54.0, -48.6, -41.4, -36.0, -31.0].map(|t| <[f32; 2]>::from(pol(t, 21.0))));
    plan.extend([31.0, 36.0, 41.4, 48.6, 54.0, 61.0].map(|t| <[f32; 2]>::from(pol(t, 21.0))));
    plan
}
/// The places that are dug out below the main floor: that lobby, and the two stairs down to it.
pub(super) fn dug() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all = vec![(low_plan(), F + LOW)];
    for side in [-1.0_f32, 1.0] {
        all.extend(
            [[40.5, 48.0], [48.0, 56.0], [56.0, 64.4]]
                .map(|[a, b]| (sector([side * a, side * b], [20.9, SHAFT + 0.2]), F + LOW)),
        );
    }
    // The hill is cut away under the main floor too: what is left of the plan, in convex pieces.
    let [w, e, n, s] = [PLAN[5][0], PLAN[14][0], PLAN[10][1], PLAN[0][1]];
    let [x0, x1, z0, z1] = [PLAN[10][0], PLAN[11][0], PLAN[8][1], PLAN[3][1]];
    all.push((boxed([x0, n, x1, s]), F - 0.3));
    all.push((boxed([w, z0, e, z1]), F - 0.3));
    for tip in [
        [PLAN[8], PLAN[9], [x0, z0]],
        [PLAN[12], PLAN[13], [x1, z0]],
        [PLAN[16], PLAN[17], [x1, z1]],
        [PLAN[2], PLAN[3], [x0, z1]],
    ] {
        all.push((tip.to_vec(), F - 0.3));
    }
    all
}
