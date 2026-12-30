//! The grounds: a lawn at the corner of the avenue under old cedars and pecans, the walk, beds along the porch, parking at the
//! east and behind, a board fence, the sign, and the trees. Places are `[u, v]` unless they are said to be on the map.

use super::*;
use crate::city::world::parcel::vec2;
use outdoors::{from_line, shrub};

/// The lot, on the map.
pub const LOT: [[f32; 2]; 8] = [
    [-6022.3, 1054.0],
    [-6057.1, 1053.1],
    [-6058.4, 1083.0],
    [-6059.1, 1105.3],
    [-6034.1, 1106.4],
    [-6034.1, 1102.5],
    [-6028.9, 1102.5],
    [-6022.1, 1102.7],
];

/// The surveyed ground every five metres from here. Points under the house are a little lower than the survey guessed.
const CORNER: Vec2 = Vec2::new(-6060.0, 1050.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 9]; 12] = [
    [63.68, 63.50, 63.43, 63.30, 63.20, 63.16, 63.11, 63.03, 62.94],
    [63.76, 63.67, 63.47, 63.33, 63.28, 63.22, 63.27, 63.28, 63.24],
    [63.91, 63.58, 63.50, 63.38, 63.32, 63.33, 63.40, 63.28, 63.28],
    [63.95, 63.66, 63.52, 63.44, 63.41, 63.35, 63.42, 63.38, 63.29],
    [64.06, 63.81, 63.63, 63.66, 63.59, 63.54, 63.41, 63.41, 63.10],
    [64.18, 63.87, 63.76, 63.77, 63.60, 63.50, 63.40, 63.49, 63.10],
    [64.31, 64.03, 63.82, 63.81, 63.65, 63.55, 63.56, 63.56, 63.20],
    [64.40, 64.28, 64.20, 64.30, 63.83, 63.75, 63.64, 63.64, 63.50],
    [64.46, 64.42, 64.35, 64.35, 64.30, 64.21, 63.79, 63.77, 63.74],
    [64.65, 64.58, 64.50, 64.42, 64.40, 64.25, 64.08, 64.07, 63.65],
    [64.93, 64.74, 64.65, 64.58, 64.54, 64.48, 64.39, 64.17, 63.70],
    [65.10, 65.24, 65.00, 64.94, 64.93, 64.84, 64.47, 64.25, 64.25],
];

/// The height of a point of the ground grid, which is `natural` away from here. The two streets keep their own.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if from_line(p, &AVENUE) < 9.0 || from_line(p, &REST_HAVEN) < 9.0 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

/// The middles of Vineville Avenue and Rest Haven Avenue, on the map.
const AVENUE: [Vec2; 4] = [
    vec2(-6152.5, 1041.3),
    vec2(-6064.2, 1045.8),
    vec2(-6025.5, 1046.2),
    vec2(-5896.9, 1051.6),
];
const REST_HAVEN: [Vec2; 3] = [vec2(-6064.2, 1045.8), vec2(-6068.0, 1153.2), vec2(-6071.1, 1205.3)];

/// The parking at the east with its way in, and the court behind, on the map.
const PARKING: [[f32; 2]; 4] = [
    [-6033.2, 1068.0],
    [-6023.0, 1067.6],
    [-6023.4, 1088.0],
    [-6032.8, 1088.6],
];
const COURT: [[f32; 2]; 4] = [
    [-6057.6, 1090.6],
    [-6032.6, 1090.2],
    [-6031.6, 1099.0],
    [-6057.8, 1097.6],
];
const JOIN: [[f32; 2]; 4] = [
    [-6033.0, 1087.5],
    [-6028.4, 1087.5],
    [-6028.6, 1098.6],
    [-6033.0, 1098.8],
];
const WALK: [[f32; 2]; 5] = [[1.0, -4.05], [3.7, -4.05], [3.7, -5.4], [-1.9, -6.3], [-1.9, -4.7]];
/// The fence of boards, on the map.
const FENCE: [Vec2; 4] = [
    vec2(-6022.5, 1064.0),
    vec2(-6022.4, 1102.2),
    vec2(-6028.9, 1102.3),
    vec2(-6034.0, 1102.3),
];
/// The sign before the cedars, on the map: it can be read by those who drive along the avenue.
const SIGN: Vec2 = Vec2::new(-6044.3, 1055.2);
/// The machine that cools the house.
const COOLER: [f32; 4] = [12.1, 8.4, 12.85, 9.15];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LOT.to_vec()), 1);
    // Needles and leaves under the cedars, and beds round the house.
    s.lay(
        tile,
        Mat::Mulch,
        &wound(vec![
            [-6041.0, 1059.0],
            [-6036.0, 1055.5],
            [-6023.0, 1055.0],
            [-6022.6, 1067.2],
            [-6033.0, 1067.4],
        ]),
        2,
    );
    for bed in [
        &[
            [3.9, -5.0],
            [9.8, -5.0],
            [13.3, -1.6],
            [13.3, 4.9],
            [9.4, 4.9],
            [9.4, -2.6],
            [3.9, -2.6],
        ][..],
        &[[-1.5, -4.0], [0.6, -4.0], [0.6, 9.7], [-1.5, 9.7]],
        &[[11.2, 4.9], [13.4, 4.9], [13.4, 17.6], [11.2, 17.6]],
    ] {
        s.lay(tile, Mat::Mulch, &on_map(bed), 2);
    }
    for part in [PARKING, COURT, JOIN] {
        s.lay(tile, Mat::Concrete, &wound(part.to_vec()), 4);
    }
    s.lay(tile, Mat::Concrete, &on_map(&WALK), 5);
    // The lines between the places for cars.
    for i in 0..4 {
        let z = 1070.6 + 2.65 * i as f32;
        s.lay(
            tile,
            Mat::Trim,
            &wound(vec![[-6027.6, z], [-6023.2, z], [-6023.2, z + 0.1], [-6027.6, z + 0.1]]),
            6,
        );
    }
}

/// Shrubs: place, size and leaves.
const SHRUBS: [([f32; 2], f32, Mat); 24] = [
    // Azaleas before the porch.
    ([4.6, -3.7], 0.75, Mat::FreshLeaf),
    ([5.7, -3.8], 0.85, Mat::DarkLeaf),
    ([6.8, -3.7], 0.8, Mat::FreshLeaf),
    ([9.6, -3.4], 0.6, Mat::DarkLeaf),
    ([10.9, -2.3], 0.75, Mat::FreshLeaf),
    ([12.0, -1.2], 0.85, Mat::DarkLeaf),
    ([12.4, 0.2], 0.8, Mat::FreshLeaf),
    ([12.5, 1.6], 0.75, Mat::DarkLeaf),
    // At the left of the steps and along the drive.
    ([-0.5, -2.9], 0.65, Mat::DarkLeaf),
    ([-0.6, -1.0], 0.9, Mat::DarkLeaf),
    ([-0.6, 0.8], 0.95, Mat::DarkLeaf),
    ([-0.6, 2.6], 0.8, Mat::DarkLeaf),
    ([-1.0, 5.2], 0.7, Mat::FreshLeaf),
    ([-1.0, 7.4], 0.9, Mat::DarkLeaf),
    ([-1.0, 9.0], 0.75, Mat::FreshLeaf),
    // The dark hedge of the west side.
    ([12.8, 10.6], 1.0, Mat::DarkLeaf),
    ([12.7, 12.0], 1.05, Mat::DarkLeaf),
    ([12.8, 13.6], 1.0, Mat::DarkLeaf),
    ([12.7, 15.0], 0.9, Mat::DarkLeaf),
    ([12.9, 16.4], 0.8, Mat::DarkLeaf),
    ([12.9, 6.2], 0.6, Mat::FreshLeaf),
    ([13.0, 7.3], 0.55, Mat::DarkLeaf),
    ([9.4, -18.6], 0.7, Mat::DarkLeaf),
    ([9.3, -14.9], 0.7, Mat::DarkLeaf),
];

pub fn build(m: &mut Model) {
    let y = map::ground(SIGN);
    for side in [1.0f32, -1.0] {
        m.sign(
            "3776",
            Mat::Navy,
            SIGN + Vec2::new(side * 0.085, 0.0),
            y + 0.95,
            Vec2::new(side, 0.0),
            0.045,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for ([u, v], size, leaf) in SHRUBS {
        shrub(s, at(u, v), size, leaf);
    }
    outdoors::fence(s, &FENCE, 1.75, (0.15, 0.13), Mat::Bark);
    // The sign: a white board between two posts.
    let y = map::ground(SIGN);
    let (x, z) = (SIGN.x, SIGN.y);
    cube(
        s,
        WHITE,
        [x - 0.05, x + 0.05],
        [y + 0.45, y + 1.4],
        [z - 0.95, z + 0.95],
    );
    for z in [z - 1.0, z + 1.0] {
        cube(s, WHITE, [x - 0.07, x + 0.07], [y - 0.3, y + 1.5], [z - 0.07, z + 0.07]);
        cube(s, WHITE, [x - 0.1, x + 0.1], [y + 1.5, y + 1.55], [z - 0.1, z + 0.1]);
    }
    for [low, high] in [[0.44, 0.5], [1.35, 1.41]] {
        cube(
            s,
            SHUTTER,
            [x - 0.06, x + 0.06],
            [y + low, y + high],
            [z - 0.93, z + 0.93],
        );
    }
    let y = map::ground(at(COOLER[0], COOLER[1]));
    cube_on(s, C(0x9a9c94), COOLER, [y - 0.1, y + 0.85]);
    drum(
        s,
        C(0x3a3c3a),
        at(12.47, 8.77).to_array(),
        (y + 0.85, 0.3),
        (y + 0.87, 0.3),
        16,
        0.0,
    );
    for i in 0..9 {
        let h = y + 0.12 + 0.075 * i as f32;
        for (f, [a, b]) in [
            (SITE.facing(COOLER[1]), [COOLER[0], COOLER[2]]),
            (SITE.right(COOLER[2]), [COOLER[1], COOLER[3]]),
        ] {
            slab(s, C(0x6d6f69), f, [a + 0.05, b - 0.05], [h, h + 0.02], [-0.01, 0.008]);
        }
    }
}
