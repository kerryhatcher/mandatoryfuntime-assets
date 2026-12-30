//! The Roxy's half-round hall with its front, as in the 1950s. `u` runs along the front from left to right, and `d` from the
//! pavement into the building. Heights are over the lab's floor, as everywhere.

use glam::Vec3;

use super::*;
use crate::city::{
    Scene,
    world::{
        kit::{Frame, Model, wound},
        masonry::{Face, Front},
        outdoors,
        parcel::Door,
    },
};

/// The same place and turn as `HOME`, but with the second axis towards the street.
pub const FRAME: Frame = Frame {
    origin: Vec2::new(298.35, 1410.42),
    u: Vec2::new(0.999_976, 0.006_981),
    v: Vec2::new(-0.006_981, 0.999_976),
};

/// The floor at the pavement, which is at 1.81, before the stage, on the stage and upstairs.
pub const FLOOR: f32 = 1.86;
pub const PIT: f32 = 0.6;
pub const STAGE: f32 = 1.6;
pub const UPPER: f32 = FLOOR + 2.9;
/// The half circle: its middle, where it starts, and its radius outside and inside.
const MIDDLE: f32 = 7.4;
const SPRING: f32 = FLOOR + 0.7;
const R: f32 = 6.2;
const INNER: f32 = R - 0.14;
/// The hall from front to back, the block before it, and the block's roof.
pub const HALL: [f32; 2] = [2.6, 40.7];
const BLOCK: [f32; 4] = [-0.1, 0.5, 14.0, 2.6];
const BLOCK_TOP: f32 = FLOOR + 3.8;
/// The wall between the lobby and the seats, the end of the balcony, the edge of the stage, and the screen.
const PARTITION: f32 = 8.0;
const BALCONY: f32 = 9.8;
const EDGE: f32 = 34.2;
const SCREEN: f32 = 38.4;
/// The floor falls towards the stage between these two.
const SLOPE: [f32; 2] = [9.0, 31.6];
const LOBBY_CEILING: f32 = FLOOR + 2.62;
/// The stair to the balcony, and the wall behind the rooms upstairs.
const STAIR: [f32; 4] = [10.2, 3.6, 11.3, 7.6];
const UPSTAIRS: f32 = 7.35;
const OFFICE: f32 = 6.3;
/// The east wall of the restrooms, and the wall between them.
const RESTROOMS: [f32; 2] = [4.0, 5.3];
/// The doors to the seats, and the pairs of doors at the street.
const HALL_DOORS: [f32; 2] = [4.75, 9.45];
const STREET_DOORS: [f32; 2] = [4.0, 10.0];
const HEAD: f32 = 2.16;
/// Rows of seats: the first, how far apart, how many, and the blocks between the aisles with their seats.
const ROWS: (f32, f32, usize) = (11.0, 1.3, 16);
const BLOCKS: [(f32, usize); 3] = [(1.85, 3), (5.2, 8), (11.0, 3)];
const SEAT: f32 = 0.56;
/// The marquee: where it leaves the wall on either side, its nose over the pavement, and its heights.
const MARQUEE: (f32, [f32; 2]) = (2.7, [0.3, -2.0]);
const BOARD: [f32; 3] = [FLOOR + 3.05, FLOOR + 4.55, FLOOR + 5.25];
/// The upright sign: from and to in `d`, half its thickness, foot and top.
const BLADE: ([f32; 2], f32, [f32; 2]) = ([0.45, -0.95], 0.17, [FLOOR + 5.25, FLOOR + 9.5]);

fn at(u: f32, d: f32) -> Vec2 {
    FRAME.at(u, -d)
}
fn rect([u0, d0, u1, d1]: [f32; 4]) -> Vec<[f32; 2]> {
    FRAME.rect([u0, -d0, u1, -d1])
}
fn p3(u: f32, y: f32, d: f32) -> Vec3 {
    let p = at(u, d);
    Vec3::new(p.x, y, p.y)
}
fn street(d: f32) -> Front {
    Front::at_v(&FRAME, -d, true)
}
fn back(d: f32) -> Front {
    Front::at_v(&FRAME, -d, false)
}
/// The height of the half circle at `u`.
fn arch(u: f32, radius: f32) -> f32 {
    SPRING + (radius * radius - (u - MIDDLE).powi(2)).max(0.0).sqrt()
}
/// The floor among the seats.
pub fn sloping(d: f32) -> f32 {
    FLOOR + (PIT - FLOOR) * ((d - SLOPE[0]) / (SLOPE[1] - SLOPE[0])).clamp(0.0, 1.0)
}

/// A wall across the building, with ways through it: middle, width and head of each.
fn across(m: &mut Model, mat: Mat, d: f32, [u0, u1]: [f32; 2], thick: f32, [low, high]: [f32; 2], ways: &[[f32; 3]]) {
    let holes: Vec<[f32; 4]> = ways
        .iter()
        .map(|&[u, wide, head]| [u - wide / 2.0 - u0, u + wide / 2.0 - u0, low, low + head])
        .collect();
    m.wall(mat, at(u0, d), at(u1, d), thick, low, high, &holes);
}
/// As `across`, for a wall from front to back.
fn along(m: &mut Model, mat: Mat, u: f32, [d0, d1]: [f32; 2], thick: f32, [low, high]: [f32; 2], ways: &[[f32; 3]]) {
    let holes: Vec<[f32; 4]> = ways
        .iter()
        .map(|&[d, wide, head]| [d - wide / 2.0 - d0, d + wide / 2.0 - d0, low, low + head])
        .collect();
    m.wall(mat, at(u, d0), at(u, d1), thick, low, high, &holes);
}

pub fn build() -> Model {
    let mut m = Model::default();
    let m = &mut m;
    let (white, plaster, wood) = (Mat::Trim, Mat::Cream, Mat::OakFloor);
    let sides = [MIDDLE - R, MIDDLE + R];

    // The foot of the hall, a low wall on each side, and the walls at its ends below the arch.
    for (u, way) in [(sides[0], 1.0), (sides[1], -1.0)] {
        let (a, b) = (u - way * 0.08, u + way * 0.16);
        m.solid(Mat::Stucco, rect([a.min(b), HALL[0], a.max(b), HALL[1]]), -1.2, SPRING);
        // The shell leans in over the floor: nobody walks into it.
        m.edge(
            at(u + way * 0.24, HALL[0]),
            at(u + way * 0.24, HALL[1]),
            0.16,
            PIT,
            SPRING + 2.4,
        );
    }
    across(
        m,
        Mat::Stucco,
        HALL[1] - 0.12,
        [sides[0] + 0.16, sides[1] - 0.16],
        0.24,
        [-1.2, STAGE - 0.12],
        &[],
    );
    across(
        m,
        Mat::Stucco,
        HALL[1] - 0.12,
        [sides[0] + 0.16, sides[1] - 0.16],
        0.24,
        [STAGE, SPRING + 1.6],
        &[[STAGE_DOOR, 1.0, HEAD]],
    );

    // Floors: the street end, the slope among the seats, the level before the stage, the stage, and upstairs.
    let (carpet, boards) = (Mat::Maroon, Mat::Concrete);
    m.floor(
        rect([BLOCK[0] + 0.1, BLOCK[1], BLOCK[2] - 0.1, HALL[0]]),
        FLOOR,
        0.25,
        Mat::Terracotta,
        boards,
    );
    m.floor(
        rect([sides[0], HALL[0], sides[1], PARTITION]),
        FLOOR,
        0.25,
        carpet,
        boards,
    );
    m.floor(
        rect([sides[0], PARTITION, sides[1], SLOPE[0]]),
        FLOOR,
        0.25,
        boards,
        boards,
    );
    m.ramp(
        at(MIDDLE, SLOPE[0]),
        at(MIDDLE, SLOPE[1]),
        R * 2.0,
        FLOOR,
        PIT,
        0.25,
        boards,
        boards,
    );
    m.floor(rect([sides[0], SLOPE[1], sides[1], EDGE]), PIT, 0.25, boards, boards);
    m.floor(rect([sides[0], EDGE, sides[1], HALL[1]]), STAGE, 0.12, wood, wood);
    m.solid(
        wood,
        rect([sides[0] + 0.16, EDGE, sides[1] - 0.16, EDGE + 0.1]),
        PIT - 0.2,
        STAGE - 0.12,
    );
    // Carpet down the two aisles.
    for u in [4.5, 10.3] {
        m.ramp(
            at(u, SLOPE[0]),
            at(u, SLOPE[1]),
            1.2,
            FLOOR + 0.012,
            PIT + 0.012,
            0.012,
            carpet,
            carpet,
        );
    }
    for u in [2.7, 12.1] {
        outdoors::steps(m, at(u, EDGE - 1.8), at(u, EDGE), 1.1, [PIT, STAGE], wood);
        // A rail on each side: nobody walks into them from beside, or slips off them.
        for side in [-0.6, 0.6] {
            let (foot, head) = (at(u + side, EDGE - 1.8), at(u + side, EDGE));
            m.edge(foot, head, 0.1, PIT, STAGE + 0.9);
            outdoors::handrail(m, foot, head, [PIT, STAGE], Mat::Metal);
        }
    }

    // The block at the front: the ticket window in the middle, and a pair of doors on each side of it.
    let [b0, d0, b1, d1] = BLOCK;
    let front = d0 + 0.12;
    let streets = STREET_DOORS.map(|u| [u, 1.66, HEAD]);
    across(m, white, front, [b0, b1], 0.24, [-0.4, FLOOR - 0.25], &[]);
    across(
        m,
        white,
        front,
        [b0, b1],
        0.24,
        [FLOOR, BLOCK_TOP],
        &[streets[0], streets[1]],
    );
    for u in [b0 + 0.12, b1 - 0.12] {
        along(m, white, u, [d0 + 0.24, d1 + 0.12], 0.24, [-0.4, BLOCK_TOP], &[]);
    }
    m.show(
        Mat::Dirt,
        rect([b0 + 0.2, d0 + 0.2, b1 - 0.2, d1]),
        BLOCK_TOP - 0.3,
        BLOCK_TOP - 0.25,
    );
    // A higher pier at the left corner.
    m.solid(
        white,
        rect([b0 - 0.06, d0 - 0.06, b0 + 0.7, d0 + 0.7]),
        -0.4,
        BLOCK_TOP + 0.35,
    );
    let rooms = [FLOOR, LOBBY_CEILING + 0.1];
    for u in [2.9, 5.6, 8.4, 11.1] {
        along(m, plaster, u, [d0 + 0.24, d1], 0.14, rooms, &[]);
    }
    across(m, plaster, d1 + 0.07, [sides[0] + 0.16, 2.97], 0.14, rooms, &[]);
    across(m, plaster, d1 + 0.07, [5.53, 8.47], 0.14, rooms, &[]);
    across(m, plaster, d1 + 0.07, [11.03, sides[1] - 0.16], 0.14, rooms, &[]);
    m.show(
        white,
        rect([b0 + 0.24, d0 + 0.24, b1 - 0.24, d1]),
        LOBBY_CEILING,
        LOBBY_CEILING + 0.03,
    );

    // The lobby: restrooms on the left, the counter for sweets between the doors to the seats, and the stair on the right.
    along(
        m,
        plaster,
        RESTROOMS[0],
        [d1 + 0.14, PARTITION - 0.07],
        0.12,
        rooms,
        &[[4.1, 0.9, HEAD], [6.6, 0.9, HEAD]],
    );
    across(
        m,
        plaster,
        RESTROOMS[1],
        [sides[0] + 0.16, RESTROOMS[0] - 0.06],
        0.12,
        rooms,
        &[],
    );
    across(
        m,
        plaster,
        PARTITION,
        [sides[0] + 0.16, sides[1] - 0.16],
        0.14,
        [FLOOR, UPPER - 0.2],
        &HALL_DOORS.map(|u| [u, 1.1, HEAD]),
    );
    m.show(
        white,
        rect([sides[0] + 0.16, d1, STAIR[0] - 0.12, PARTITION - 0.07]),
        LOBBY_CEILING,
        LOBBY_CEILING + 0.03,
    );
    m.show(
        white,
        rect([STAIR[0] - 0.12, d1, sides[1] - 0.16, STAIR[1]]),
        LOBBY_CEILING,
        LOBBY_CEILING + 0.03,
    );
    m.solid(wood, rect([5.9, 6.3, 8.2, 6.85]), FLOOR, FLOOR + 0.95);
    m.solid(
        Mat::ClearGlass,
        rect([5.95, 6.33, 8.15, 6.8]),
        FLOOR + 0.95,
        FLOOR + 1.3,
    );
    m.show(Mat::Steel, rect([5.9, 6.3, 8.2, 6.85]), FLOOR + 1.3, FLOOR + 1.33);
    for u in [5.95, 8.15] {
        m.solid(
            wood,
            rect([u - 0.05, 6.85, u + 0.05, PARTITION - 0.07]),
            FLOOR,
            FLOOR + 0.95,
        );
    }
    for (i, u) in [6.15, 6.55, 6.95, 7.35, 7.75].into_iter().enumerate() {
        m.show(
            [Mat::RedCloth, Mat::Yellow, Mat::BlueCloth, Mat::Orange, Mat::Green][i],
            rect([u, 6.42, u + 0.25, 6.7]),
            FLOOR + 0.95,
            FLOOR + 1.08,
        );
    }
    // The machine for popcorn on the shelf behind it.
    m.solid(wood, rect([6.1, 7.5, 8.0, PARTITION - 0.07]), FLOOR, FLOOR + 0.9);
    m.show(Mat::RedCloth, rect([6.7, 7.5, 7.3, 7.9]), FLOOR + 0.9, FLOOR + 1.1);
    m.show(
        Mat::ClearGlass,
        rect([6.72, 7.52, 7.28, 7.88]),
        FLOOR + 1.1,
        FLOOR + 1.6,
    );
    m.show(Mat::Butter, rect([6.76, 7.56, 7.24, 7.84]), FLOOR + 1.1, FLOOR + 1.3);
    m.show(Mat::RedCloth, rect([6.7, 7.5, 7.3, 7.9]), FLOOR + 1.6, FLOOR + 1.75);
    // In the restrooms: a basin and a closet each.
    for (d, end) in [(3.0, 1.0), (7.6, -1.0)] {
        m.solid(
            Mat::WhitePaint,
            rect([3.0, d - 0.2, 3.5, d + 0.2]),
            FLOOR + 0.6,
            FLOOR + 0.85,
        );
        m.solid(
            Mat::WhitePaint,
            rect([1.75, d - 0.2, 2.15, d + 0.2]),
            FLOOR,
            FLOOR + 0.42,
        );
        m.solid(
            Mat::WhitePaint,
            rect([1.75, d - 0.22 * end - 0.08, 2.15, d - 0.22 * end + 0.08]),
            FLOOR + 0.42,
            FLOOR + 0.8,
        );
        m.solid(
            Mat::Sage,
            rect([
                2.4,
                (d - 0.3 * end).min(d + 0.9 * end),
                2.44,
                (d - 0.3 * end).max(d + 0.9 * end),
            ]),
            FLOOR + 0.2,
            FLOOR + 1.9,
        );
    }

    // The stair, with a wall on both sides of it, and what is upstairs: office, projection room and the small balcony.
    let [s0, a, s1, b] = STAIR;
    outdoors::steps(
        m,
        at((s0 + s1) / 2.0, a),
        at((s0 + s1) / 2.0, b),
        s1 - s0,
        [FLOOR, UPPER],
        wood,
    );
    along(m, plaster, s0 - 0.06, [a, b], 0.12, [FLOOR, UPPER + 2.3], &[]);
    along(
        m,
        plaster,
        s1 + 0.06,
        [a, PARTITION - 0.07],
        0.12,
        [FLOOR, UPPER + 1.9],
        &[],
    );
    let [left, right] = [MIDDLE - 4.7, MIDDLE + 4.7];
    for plan in [[left - 0.6, d1 + 0.14, s0, b], [left - 0.6, b, right + 0.6, BALCONY]] {
        m.floor(rect(plan), UPPER, 0.2, carpet, plaster);
    }
    let up = [UPPER, UPPER + 2.3];
    // The lining with the windows, which is drawn below.
    m.edge(
        at(left, HALL[0] + 0.15),
        at(s0 - 0.12, HALL[0] + 0.15),
        0.3,
        up[0],
        up[1],
    );
    across(
        m,
        plaster,
        UPSTAIRS,
        [left, s0 - 0.12],
        0.12,
        up,
        &[[4.75, 0.9, HEAD], [9.35, 0.9, HEAD]],
    );
    along(m, plaster, OFFICE, [d1 + 0.14, UPSTAIRS - 0.06], 0.12, up, &[]);
    along(
        m,
        plaster,
        left,
        [d1 + 0.14, BALCONY - 0.12],
        0.12,
        [UPPER, UPPER + 1.7],
        &[],
    );
    along(m, plaster, right, [b, BALCONY - 0.12], 0.12, [UPPER, UPPER + 1.7], &[]);
    across(
        m,
        plaster,
        a - 0.06,
        [s0 - 0.12, s1 + 0.12],
        0.12,
        [LOBBY_CEILING + 0.03, UPPER + 2.0],
        &[],
    );
    m.show(
        white,
        rect([left + 0.06, d1 + 0.14, s0 - 0.12, UPSTAIRS + 0.06]),
        UPPER + 2.3,
        UPPER + 2.33,
    );
    m.solid(
        plaster,
        rect([left - 0.6, BALCONY - 0.12, right + 0.6, BALCONY]),
        UPPER - 0.35,
        UPPER + 0.8,
    );
    m.solid(
        wood,
        rect([left - 0.6, BALCONY - 0.16, right + 0.6, BALCONY + 0.04]),
        UPPER + 0.8,
        UPPER + 0.86,
    );
    for u in [3.4, 11.4] {
        m.solid(
            plaster,
            rect([u - 0.1, BALCONY - 0.35, u + 0.1, BALCONY - 0.15]),
            FLOOR - 0.1,
            UPPER - 0.2,
        );
    }
    // The desk in the office with its chair, and the two projectors.
    m.solid(wood, rect([3.2, 3.6, 4.6, 4.3]), UPPER, UPPER + 0.76);
    chair(m, [3.9, 4.75], UPPER);
    m.solid(Mat::Ivy, rect([4.9, 3.0, 5.4, 3.6]), UPPER, UPPER + 1.3);
    for u in [6.9, 8.0] {
        m.solid(Mat::Charcoal, rect([u - 0.18, 6.0, u + 0.18, 6.6]), UPPER, UPPER + 0.9);
        m.solid(
            Mat::Steel,
            rect([u - 0.14, 5.9, u + 0.14, 6.75]),
            UPPER + 0.9,
            UPPER + 1.35,
        );
        m.show(
            Mat::Charcoal,
            rect([u - 0.05, 6.75, u + 0.05, 7.0]),
            UPPER + 1.05,
            UPPER + 1.17,
        );
    }
    m.solid(wood, rect([6.4, 3.0, 8.6, 3.5]), UPPER, UPPER + 0.85);
    for i in 0..5 {
        m.show(
            Mat::Steel,
            rect([6.5 + i as f32 * 0.42, 3.06, 6.86 + i as f32 * 0.42, 3.42]),
            UPPER + 0.85,
            UPPER + 0.9,
        );
    }

    // The seats: red leather, in rows far enough apart to let others pass.
    for row in 0..ROWS.2 {
        let d = ROWS.0 + ROWS.1 * row as f32;
        for (u, count) in BLOCKS {
            seats(m, u, d, count, sloping(d + 0.25));
        }
    }
    seats(m, 4.0, 8.75, 12, UPPER);

    // The stage: walls beside its opening, the screen with its black edge, and curtains.
    for [u0, u1] in [[sides[0] + 0.16, MIDDLE - 4.2], [MIDDLE + 4.2, sides[1] - 0.16]] {
        across(m, plaster, EDGE + 0.6, [u0, u1], 0.16, [STAGE, SPRING + 2.2], &[]);
    }
    m.solid(
        Mat::Charcoal,
        rect([MIDDLE - 3.4, SCREEN, MIDDLE + 3.4, SCREEN + 0.08]),
        STAGE + 0.7,
        STAGE + 5.5,
    );
    m.show(
        Mat::WhitePaint,
        rect([MIDDLE - 3.2, SCREEN - 0.02, MIDDLE + 3.2, SCREEN]),
        STAGE + 0.9,
        STAGE + 5.3,
    );
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            let u = MIDDLE + side * (3.45 + 0.17 * i as f32);
            m.solid(
                Mat::RedCloth,
                rect([
                    u - 0.08,
                    SCREEN - 0.35 + 0.07 * (i % 2) as f32,
                    u + 0.08,
                    SCREEN - 0.15 + 0.07 * (i % 2) as f32,
                ]),
                STAGE,
                STAGE + 5.2,
            );
        }
    }
    // A microphone for the talent show.
    m.solid(
        Mat::Charcoal,
        rect([MIDDLE - 0.14, 35.86, MIDDLE + 0.14, 36.14]),
        STAGE,
        STAGE + 0.04,
    );
    m.solid(
        Mat::Steel,
        rect([MIDDLE - 0.015, 35.985, MIDDLE + 0.015, 36.015]),
        STAGE + 0.04,
        STAGE + 1.4,
    );
    m.show(
        Mat::SilverCar,
        rect([MIDDLE - 0.05, 35.94, MIDDLE + 0.05, 36.04]),
        STAGE + 1.4,
        STAGE + 1.56,
    );

    // The landing and steps behind the stage door.
    let end = HALL[1];
    let foot = at(STAGE_DOOR + 5.0, end + 0.65);
    m.floor(
        rect([STAGE_DOOR - 0.8, end, STAGE_DOOR + 1.0, end + 1.3]),
        STAGE,
        0.2,
        boards,
        boards,
    );
    m.solid(
        boards,
        rect([STAGE_DOOR - 0.75, end + 0.05, STAGE_DOOR + 0.95, end + 1.25]),
        -1.2,
        STAGE - 0.2,
    );
    outdoors::steps(
        m,
        foot,
        at(STAGE_DOOR + 1.0, end + 0.65),
        1.2,
        [crate::map::ground(foot), STAGE],
        boards,
    );
    outdoors::handrail(
        m,
        at(STAGE_DOOR + 4.9, end + 1.25),
        at(STAGE_DOOR + 1.0, end + 1.25),
        [crate::map::ground(foot) + 0.06, STAGE],
        Mat::Metal,
    );
    for (from, to) in [
        ((STAGE_DOOR - 0.75, end + 1.25), (STAGE_DOOR + 1.0, end + 1.25)),
        ((STAGE_DOOR - 0.75, end + 0.05), (STAGE_DOOR - 0.75, end + 1.25)),
    ] {
        m.wall(
            Mat::Metal,
            at(from.0, from.1),
            at(to.0, to.1),
            0.05,
            STAGE + 0.86,
            STAGE + 0.92,
            &[],
        );
        m.edge(at(from.0, from.1), at(to.0, to.1), 0.05, STAGE, STAGE + 0.9);
    }

    // Few lamps, as in any cinema.
    for (u, d, y, lumens, reach) in [
        (4.0, 1.6, LOBBY_CEILING - 0.3, 20_000.0, 5.0),
        (10.0, 1.6, LOBBY_CEILING - 0.3, 20_000.0, 5.0),
        (7.0, 4.4, LOBBY_CEILING - 0.35, 45_000.0, 8.0),
        (2.8, 5.3, LOBBY_CEILING - 0.2, 12_000.0, 5.0),
        (4.0, 5.2, UPPER + 2.0, 16_000.0, 5.0),
        (7.6, 4.8, UPPER + 2.0, 16_000.0, 5.0),
        (10.7, 8.6, UPPER + 1.9, 16_000.0, 6.0),
        (MIDDLE, 14.0, FLOOR + 5.8, 60_000.0, 13.0),
        (MIDDLE, 22.0, FLOOR + 5.6, 60_000.0, 13.0),
        (MIDDLE, 30.0, FLOOR + 5.4, 50_000.0, 13.0),
        (MIDDLE, 36.0, FLOOR + 5.6, 70_000.0, 11.0),
        (MIDDLE, -0.6, BOARD[0] - 0.3, 60_000.0, 9.0),
    ] {
        m.light(at(u, d), y, lumens, reach);
    }
    std::mem::take(m)
}

/// The middle of the door at the back of the stage.
const STAGE_DOOR: f32 = 3.6;

fn chair(m: &mut Model, [u, d]: [f32; 2], floor: f32) {
    m.solid(
        Mat::OakFloor,
        rect([u - 0.22, d - 0.22, u + 0.22, d + 0.22]),
        floor + 0.4,
        floor + 0.45,
    );
    m.solid(
        Mat::OakFloor,
        rect([u - 0.22, d + 0.18, u + 0.22, d + 0.22]),
        floor + 0.45,
        floor + 0.9,
    );
    for (a, b) in [(-0.19, -0.19), (0.19, -0.19), (-0.19, 0.19), (0.19, 0.19)] {
        m.show(
            Mat::OakFloor,
            rect([u + a - 0.02, d + b - 0.02, u + a + 0.02, d + b + 0.02]),
            floor,
            floor + 0.4,
        );
    }
}

/// A row of seats that look at the stage, with arms between them. `d` is at their backs.
fn seats(m: &mut Model, u: f32, d: f32, count: usize, floor: f32) {
    for i in 0..count {
        let (a, b) = (u + SEAT * i as f32 + 0.035, u + SEAT * (i + 1) as f32 - 0.035);
        m.solid(
            Mat::RedCloth,
            rect([a, d + 0.1, b, d + 0.44]),
            floor + 0.36,
            floor + 0.46,
        );
        m.solid(Mat::RedCloth, rect([a, d, b, d + 0.09]), floor + 0.36, floor + 0.86);
    }
    for i in 0..=count {
        let x = u + SEAT * i as f32;
        m.solid(
            Mat::Metal,
            rect([x - 0.03, d + 0.03, x + 0.03, d + 0.44]),
            floor - 0.03,
            floor + 0.6,
        );
    }
}

pub fn doors() -> Vec<Door> {
    let door = |id,
                label,
                [u, d]: [f32; 2],
                y: f32,
                along: Vec2,
                into: Vec2,
                width: f32,
                mat: Mat,
                panes: usize,
                open: bool| {
        let hinge = at(u, d);
        Door {
            id,
            label,
            hinge: Vec3::new(hinge.x, y, hinge.y),
            along,
            into,
            width,
            height: HEAD - 0.04,
            mat,
            panes,
            open,
        }
    };
    let (u, d) = (FRAME.u, -FRAME.v);
    let street = |id, middle: f32, way: f32| {
        door(
            id,
            "Roxy door",
            [middle - way * 0.82, BLOCK[1] - 0.01],
            FLOOR,
            u * way,
            -d,
            0.81,
            Mat::Maroon,
            1,
            false,
        )
    };
    let seats = |id, middle: f32| {
        door(
            id,
            "Door to the seats",
            [middle - 0.54, PARTITION],
            FLOOR,
            u,
            d,
            1.08,
            Mat::Maroon,
            1,
            true,
        )
    };
    let room = |id, label, middle: f32| {
        door(
            id,
            label,
            [RESTROOMS[0], middle - 0.44],
            FLOOR,
            d,
            -u,
            0.88,
            Mat::OakFloor,
            0,
            false,
        )
    };
    let upstairs = |id, label, middle: f32| {
        door(
            id,
            label,
            [middle - 0.44, UPSTAIRS],
            UPPER,
            u,
            -d,
            0.88,
            Mat::OakFloor,
            0,
            false,
        )
    };
    vec![
        street("roxy_front_1", STREET_DOORS[0], 1.0),
        street("roxy_front_2", STREET_DOORS[0], -1.0),
        street("roxy_front_3", STREET_DOORS[1], 1.0),
        street("roxy_front_4", STREET_DOORS[1], -1.0),
        seats("roxy_seats_left", HALL_DOORS[0]),
        seats("roxy_seats_right", HALL_DOORS[1]),
        room("roxy_women", "Women's restroom door", 4.1),
        room("roxy_men", "Men's restroom door", 6.6),
        upstairs("roxy_office", "Office door", 4.75),
        upstairs("roxy_projection", "Projection room door", 9.35),
        door(
            "roxy_stage",
            "Stage door",
            [STAGE_DOOR - 0.49, HALL[1] + 0.01],
            STAGE,
            u,
            d,
            0.98,
            Mat::PaintGrey,
            0,
            false,
        ),
    ]
}

/// The steps of the half circle, as places across the hall.
fn round(radius: f32, parts: usize) -> Vec<[f32; 2]> {
    (0..=parts)
        .map(|i| {
            let (sin, cos) = (std::f32::consts::PI * (1.0 - i as f32 / parts as f32)).sin_cos();
            [MIDDLE + radius * cos, SPRING + radius * sin]
        })
        .collect()
}

/// A flat wall that fills the arch at `d`, down to a height that depends on the place.
fn fill(s: &mut Scene, mat: Mat, d: f32, front: Front, radius: f32, foot: impl Fn(f32) -> f32) {
    const PARTS: usize = 62;
    let u = |i: usize| MIDDLE - radius + 2.0 * radius * i as f32 / PARTS as f32;
    for i in 0..PARTS {
        let (a, b) = (u(i), u(i + 1));
        let low = foot((a + b) / 2.0);
        let (ya, yb) = (arch(a, radius).max(low), arch(b, radius).max(low));
        if ya.max(yb) - low > 0.01 {
            s.mat(mat).quad(
                [p3(a, low, d), p3(b, low, d), p3(b, yb, d), p3(a, ya, d)],
                front.face.out,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    shell_of_steel(s);
    face(s);
    signs(s);
}

fn shell_of_steel(s: &mut Scene) {
    // Pale ribbed steel outside, and a painted lining within.
    let (outside, lining) = (round(R, 32), round(INNER, 32));
    let away = |p: [f32; 2], q: [f32; 2]| {
        let way = Vec2::new((p[0] + q[0]) / 2.0 - MIDDLE, (p[1] + q[1]) / 2.0 - SPRING).normalize();
        Vec3::new(FRAME.u.x * way.x, way.y, FRAME.u.y * way.x)
    };
    let [a, b] = HALL;
    for (line, mat, way, [a, b]) in [
        (&outside, Mat::Roof, 1.0, [a, b]),
        (&lining, Mat::Cream, -1.0, [a + 0.13, b - 0.24]),
    ] {
        for w in line.windows(2) {
            let corners = [
                p3(w[0][0], w[0][1], a),
                p3(w[1][0], w[1][1], a),
                p3(w[1][0], w[1][1], b),
                p3(w[0][0], w[0][1], b),
            ];
            s.mat(mat).quad(corners, away(w[0], w[1]) * way);
        }
    }
    let hoop = |s: &mut Scene, mat: Mat, line: &[[f32; 2]], d: f32, wide: f32, thick: f32| {
        for w in line.windows(2) {
            let (p, q) = (p3(w[0][0], w[0][1], d), p3(w[1][0], w[1][1], d));
            s.mat(mat).tilted_block(
                (p + q) / 2.0,
                (q - p).normalize(),
                away(w[0], w[1]),
                Vec3::new(p.distance(q) + 0.02, thick, wide),
            );
        }
    };
    // Laps of the sheets outside, the steel ribs within the hall, and the pale edge of the front.
    for i in 0..31 {
        hoop(
            s,
            Mat::Steel,
            &round(R + 0.01, 24),
            a + 0.6 + i as f32 * 1.22,
            0.05,
            0.03,
        );
    }
    for i in 0..10 {
        hoop(
            s,
            Mat::PaintGrey,
            &round(INNER - 0.05, 20),
            10.4 + i as f32 * 2.44,
            0.1,
            0.1,
        );
    }
    hoop(s, Mat::Trim, &round(R - 0.03, 32), a - 0.03, 0.2, 0.2);
    // Round ventilators with wide caps.
    for i in 0..6 {
        let p = at(MIDDLE - 0.2, 6.4 + i as f32 * 6.3);
        let top = SPRING + R;
        s.shaft(Mat::Steel, p, (top - 0.1, top + 0.4), (0.3, 0.3));
        s.shaft(Mat::Steel, p, (top + 0.4, top + 0.62), (0.42, 0.5));
        s.shaft(Mat::Steel, p, (top + 0.62, top + 0.7), (0.5, 0.2));
    }
}

/// The front of the arch and of the block under it.
fn face(s: &mut Scene) {
    let front = street(HALL[0]);
    fill(s, Mat::Trim, HALL[0], front, R - 0.02, |_| BLOCK_TOP - 0.3);
    // The shadow lines of the boards.
    for i in 0..26 {
        let y = BLOCK_TOP - 0.1 + i as f32 * 0.17;
        let half = ((R - 0.15).powi(2) - (y - SPRING).powi(2)).max(0.0).sqrt();
        if half > 0.3 {
            s.on_front(Mat::PaintGrey, front, MIDDLE, (y - 0.02, y), half * 2.0, 0.0, 0.012);
        }
    }
    let windows = [3.7, 5.6, 9.2, 11.1];
    for u in windows {
        s.sash(
            front,
            u,
            (UPPER + 0.95, UPPER + 2.2),
            0.75,
            (2, 2),
            Mat::Trim,
            Mat::Trim,
        );
        s.on_front(Mat::Trim, front, u, (UPPER + 0.85, UPPER + 2.32), 0.97, 0.0, 0.03);
    }
    // The same windows from the rooms upstairs, in a lining. The last one is over the stair, behind a wall.
    let within = back(HALL[0] + 0.14);
    fill(s, Mat::Cream, HALL[0] + 0.14, within, INNER, |_| LOBBY_CEILING + 0.03);
    for u in &windows[..3] {
        s.sash(
            within,
            *u,
            (UPPER + 0.95, UPPER + 2.2),
            0.75,
            (2, 2),
            Mat::Trim,
            Mat::Trim,
        );
    }
    // The way in: the ticket window with its hatch, cases for posters, and a step of light under the marquee.
    let wall = street(BLOCK[1]);
    s.on_front(Mat::Maroon, wall, 7.0, (FLOOR + 0.02, FLOOR + 1.0), 2.5, 0.0, 0.05);
    s.on_front(Mat::Steel, wall, 7.0, (FLOOR + 1.0, FLOOR + 2.2), 1.7, 0.0, 0.05);
    s.on_front(
        Mat::LitWindow,
        wall,
        7.0,
        (FLOOR + 1.06, FLOOR + 2.14),
        1.58,
        0.05,
        0.01,
    );
    s.on_front(Mat::Charcoal, wall, 7.0, (FLOOR + 1.06, FLOOR + 1.2), 0.4, 0.06, 0.01);
    s.on_front(Mat::Steel, wall, 7.0, (FLOOR + 1.0, FLOOR + 1.04), 1.0, 0.05, 0.12);
    words(s, wall, 7.0, FLOOR + 2.36, "TICKETS", Mat::Charcoal, 0.022, 0.01);
    // A plaque of our time by the right doors. Its words are in `data/inscriptions.txt`.
    s.on_front(Mat::Gold, wall, 8.71, (FLOOR + 1.25, FLOOR + 1.75), 0.6, 0.0, 0.025);
    s.on_front(Mat::Bark, wall, 8.71, (FLOOR + 1.28, FLOOR + 1.72), 0.54, 0.025, 0.006);
    for (y, line, pixel) in [(1.56, "THE ROXY", 0.009), (1.43, "1949", 0.007)] {
        words(s, wall, 8.71, FLOOR + y, line, Mat::Gold, pixel, 0.034);
    }
    for (u, mats) in [(1.9, [Mat::Navy, Mat::Orange]), (12.2, [Mat::Ivy, Mat::Butter])] {
        s.on_front(Mat::Steel, wall, u, (FLOOR + 0.7, FLOOR + 2.0), 1.0, 0.0, 0.05);
        s.on_front(mats[0], wall, u, (FLOOR + 0.76, FLOOR + 1.94), 0.88, 0.05, 0.006);
        s.on_front(mats[1], wall, u, (FLOOR + 1.0, FLOOR + 1.5), 0.6, 0.056, 0.006);
    }
    // The back: the same steel, two doors and nothing more.
    let rear = back(HALL[1]);
    fill(s, Mat::Roof, HALL[1], rear, R - 0.02, |u| {
        if (u - STAGE_DOOR).abs() < 0.55 {
            STAGE + HEAD
        } else {
            SPRING
        }
    });
    fill(s, Mat::Cream, HALL[1] - 0.25, street(HALL[1]), INNER, |u| {
        if (u - STAGE_DOOR).abs() < 0.55 {
            STAGE + HEAD
        } else {
            SPRING
        }
    });
    s.on_front(Mat::PaintGrey, rear, 11.0, (STAGE, STAGE + 2.1), 1.0, 0.0, 0.05);
}

/// Letters on a front.
#[allow(clippy::too_many_arguments)]
fn words(s: &mut Scene, front: Front, along: f32, y: f32, text: &str, mat: Mat, pixel: f32, out: f32) {
    s.letters(
        mat,
        text,
        front.face.at(front.aside(along), y, out),
        front.face.right,
        front.face.out,
        pixel,
    );
}

fn signs(s: &mut Scene) {
    let (half, [wall, nose]) = MARQUEE;
    let [foot, middle, top] = BOARD;
    let blunt = 0.35;
    let plan = [
        [MIDDLE - half, wall],
        [MIDDLE - blunt, nose],
        [MIDDLE + blunt, nose],
        [MIDDLE + half, wall],
    ];
    let outline = wound(plan.iter().map(|&[u, d]| at(u, d).into()).collect());
    let red = s.mat(Mat::Maroon);
    red.walls(&outline, foot, top);
    red.sheet(&outline, top, true);
    s.mat(Mat::Trim).sheet(&outline, foot, false);
    // Lamps in rows under it.
    for i in 0..6 {
        let d = wall - 0.3 - (wall - nose - 0.5) * i as f32 / 5.0;
        let reach = blunt + (half - blunt) * (d - nose) / (wall - nose) - 0.3;
        let count = (reach / 0.42).max(1.0) as i32;
        for k in -count..=count {
            s.shaft(
                Mat::SignGlow,
                at(MIDDLE + reach * k as f32 / count as f32, d),
                (foot - 0.06, foot),
                (0.05, 0.05),
            );
        }
    }
    // The boards on its two slanting faces, and the plain nose between them.
    let films: [&[&str]; 2] = [&["SITTING", "PRETTY"], &["OPENS", "NOV 14"]];
    for (i, (from, to)) in [(plan[0], plan[1]), (plan[2], plan[3])].into_iter().enumerate() {
        let f = Face::between(at(from[0], from[1]), at(to[0], to[1]), 0.0);
        let wide = at(from[0], from[1]).distance(at(to[0], to[1]));
        s.on_face(Mat::WhitePaint, f, 0.0, (foot + 0.16, middle), wide - 0.3, 0.0, 0.03);
        for (k, line) in films[i].iter().enumerate() {
            s.letters(
                Mat::Charcoal,
                line,
                f.at(0.0, middle - 0.4 - 0.6 * k as f32, 0.035),
                f.right,
                f.out,
                0.058,
            );
        }
        s.letters(
            Mat::SignGlow,
            "THEATRE",
            f.at(0.0, (middle + top) / 2.0, 0.02),
            f.right,
            f.out,
            0.062,
        );
        s.on_face(Mat::SignGlow, f, 0.0, (foot + 0.02, foot + 0.09), wide - 0.1, 0.0, 0.03);
        for y in [middle + 0.03, top - 0.05] {
            s.on_face(Mat::Gold, f, 0.0, (y - 0.025, y + 0.025), wide - 0.1, 0.0, 0.03);
        }
    }

    // The upright sign over it, with steps at its top and a thin rod.
    let ([a, b], thick, [low, high]) = BLADE;
    let post = |s: &mut Scene, mat: Mat, grow: f32, low: f32, high: f32| {
        let plan = wound(rect([MIDDLE - thick - grow, b - grow, MIDDLE + thick + grow, a + grow]));
        let batch = s.mat(mat);
        batch.walls(&plan, low, high);
        batch.sheet(&plan, high, true);
    };
    post(s, Mat::Maroon, 0.0, low, high);
    post(s, Mat::Gold, 0.03, low, low + 0.08);
    post(s, Mat::Gold, 0.03, high - 0.08, high);
    post(s, Mat::Maroon, -0.08, high, high + 0.18);
    post(s, Mat::Gold, -0.13, high + 0.18, high + 0.32);
    s.shaft(
        Mat::Steel,
        at(MIDDLE, (a + b) / 2.0),
        (high + 0.32, high + 1.1),
        (0.02, 0.012),
    );
    for front in [
        Front::at_u(&FRAME, MIDDLE - thick, false),
        Front::at_u(&FRAME, MIDDLE + thick, true),
    ] {
        for (i, letter) in ["R", "O", "X", "Y"].into_iter().enumerate() {
            words(
                s,
                front,
                -(a + b) / 2.0,
                high - 0.62 - i as f32 * 1.0,
                letter,
                Mat::SignGlow,
                0.125,
                0.02,
            );
        }
    }
    // A board with posters that stands on the pavement.
    for (d, front) in [(-0.95, true), (-0.85, false)] {
        let f = if front { street(-0.95) } else { back(-0.85) };
        s.on_front(Mat::Trim, f, 11.6, (FLOOR + 0.1, FLOOR + 1.2), 0.7, -0.03, 0.03);
        s.on_front(Mat::Orange, f, 11.6, (FLOOR + 0.35, FLOOR + 1.1), 0.56, 0.0, 0.006);
        for side in [-0.3, 0.3] {
            let foot = crate::map::ground(at(11.6 + side, d));
            s.shaft(Mat::Trim, at(11.6 + side, d), (foot, FLOOR + 0.12), (0.025, 0.025));
        }
    }
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (rect([MIDDLE - R, HALL[0], MIDDLE + R, HALL[1]]), SPRING + R),
        (rect(BLOCK), BLOCK_TOP),
    ]
}
