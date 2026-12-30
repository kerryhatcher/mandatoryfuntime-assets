//! The way on foot from the church to the scout hut: a crosswalk, a raised landing with two benches between low brick walls, brick
//! stairs down the bank to a basketball court, and a terraced path that goes round behind the court to the trail.
//!
//! The owner marked and described it. What is not known, such as how many steps there are, the hoops and the lines, is guessed.

use super::*;

/// The corners of the court, which is level, and its height.
pub const COURT: [[f32; 2]; 4] = [
    [-1609.0, -2412.0],
    [-1600.0, -2417.0],
    [-1594.0, -2402.0],
    [-1605.0, -2399.0],
];
const LEVEL: f32 = 20.0;
/// The wall that holds the bank on the uphill side.
const WALL: [[f32; 2]; 4] = [
    [-1598.6, -2419.0],
    [-1592.7, -2408.6],
    [-1590.6, -2404.7],
    [-1592.3, -2403.6],
];
const WALL_TOP: f32 = 20.85;

/// The landing in the car park, and the bars of the crosswalk that leads to it, between two lines.
const LANDING: [[f32; 2]; 4] = [
    [-1570.7, -2408.0],
    [-1576.4, -2409.2],
    [-1577.8, -2404.9],
    [-1572.0, -2403.1],
];
const CROSSING: [[[f32; 2]; 2]; 2] = [
    [[-1563.4, -2409.2], [-1570.5, -2407.1]],
    [[-1562.7, -2406.8], [-1569.8, -2404.7]],
];

/// The benches: the middle of each and the way that a sitter looks, towards the other.
const BENCHES: [([f32; 2], [f32; 2]); 2] = [([-1576.1, -2403.2], [-0.31, -0.95]), ([-1577.1, -2406.3], [0.31, 0.95])];
/// The flights of the stairs: from the foot to the head, and their heights.
const STAIRS: [([[f32; 2]; 2], [f32; 2]); 2] = [
    ([[-1588.2, -2401.5], [-1585.0, -2402.5]], [20.91, 22.25]),
    ([[-1584.2, -2402.75], [-1580.0, -2404.05]], [22.25, 23.07]),
];
const WIDE: f32 = 2.2;
/// From the car park to the head of the stairs, and from their foot to the court.
const WALKS: [&[[f32; 2]]; 2] = [
    &[[-1576.6, -2404.8], [-1580.0, -2404.05]],
    &[[-1588.1, -2401.5], [-1590.2, -2401.4], [-1593.4, -2402.0]],
];
/// The terraced path from the foot of the stairs to the trail. Its last part, from the south-western corner of the court, is a guess.
const PATH: [[f32; 2]; 11] = [
    [-1588.0, -2401.3],
    [-1586.4, -2399.4],
    [-1586.2, -2398.0],
    [-1586.9, -2395.5],
    [-1590.3, -2393.0],
    [-1594.4, -2392.3],
    [-1599.1, -2394.3],
    [-1601.8, -2396.2],
    [-1606.0, -2397.4],
    [-1612.0, -2402.0],
    [-1620.6, -2407.5],
];
const LIGHT: Vec2 = Vec2::new(-1574.5, -2395.0);
const HOOP: ([f32; 2], [f32; 2]) = ([-1599.6, -2400.1], [-0.31, -0.95]);

/// Clipped shrubs along the car park, and one tall evergreen.
const SHRUBS: [([f32; 2], f32); 8] = [
    ([-1578.6, -2401.6], 0.65),
    ([-1577.6, -2399.6], 0.6),
    ([-1576.7, -2397.4], 0.65),
    ([-1579.6, -2407.9], 0.65),
    ([-1580.4, -2410.0], 0.6),
    ([-1581.2, -2412.0], 0.65),
    ([-1579.8, -2399.6], 0.55),
    ([-1581.7, -2408.6], 0.55),
];
const EVERGREEN: Vec2 = Vec2::new(-1578.8, -2396.2);

/// A painted strip.
fn band(a: Vec2, b: Vec2, wide: f32) -> Vec<[f32; 2]> {
    kit::wound(Model::band(a, b, wide))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::Concrete, &COURT, 1);
    // The key and the lines before the hoop.
    let (at, out) = (Vec2::from(HOOP.0), Vec2::from(HOOP.1).normalize());
    let from = at + out * 0.6;
    for side in [-1.8, 1.8] {
        let edge = from + out.perp() * side;
        s.paint_in(tile, Mat::WhitePaint, &band(edge, edge + out * 5.4, 0.06), 2);
    }
    let far = from + out * 5.4;
    s.paint_in(
        tile,
        Mat::WhitePaint,
        &band(far - out.perp() * 1.8, far + out.perp() * 1.8, 0.06),
        2,
    );
    s.paint_in(tile, Mat::Concrete, &kit::wound(LANDING.to_vec()), 4);
    for ends in CROSSING {
        s.paint_in(tile, Mat::WhitePaint, &band(ends[0].into(), ends[1].into(), 0.14), 4);
    }
    for i in 0..=6 {
        let [a, b] = CROSSING.map(|[from, to]| Vec2::from(from).lerp(to.into(), i as f32 / 6.0));
        s.paint_in(tile, Mat::WhitePaint, &band(a, b, 0.14), 4);
    }
    for walk in WALKS {
        for piece in ribbon(&line(walk), WIDE - 0.4) {
            s.paint_in(tile, Mat::RedPaver, &piece, 2);
        }
    }
    for piece in ribbon(&line(&PATH), 1.5) {
        s.paint_in(tile, Mat::Dirt, &piece, 1);
    }
}

/// The low brick walls round a bench: behind it and at both of its ends.
fn knee_walls() -> impl Iterator<Item = [Vec2; 2]> {
    BENCHES.into_iter().flat_map(|(at, out)| {
        let (at, out) = (Vec2::from(at), Vec2::from(out).normalize());
        let (back, side) = (at - out * 0.5, out.perp() * 1.1);
        [
            [back - side, back + side],
            [back - side + out * 0.12, back - side + out * 0.85],
            [back + side + out * 0.12, back + side + out * 0.85],
        ]
    })
}

pub fn build(m: &mut Model) {
    for ends in WALL.windows(2) {
        let (a, b) = (Vec2::from(ends[0]), Vec2::from(ends[1]));
        let on = (b - a).normalize() * 0.14;
        m.solid(
            Mat::RedBrick,
            Model::band(a - on, b + on, 0.28),
            LEVEL - 0.6,
            WALL_TOP - 0.07,
        );
        m.show(
            Mat::Stone,
            Model::band(a - on * 1.2, b + on * 1.2, 0.34),
            WALL_TOP - 0.07,
            WALL_TOP,
        );
        // Nobody steps off the bank onto the court.
        m.edge(a, b, 0.2, WALL_TOP, WALL_TOP + 0.9);
    }
    for ([foot, head], heights) in STAIRS {
        outdoors::steps(m, foot.into(), head.into(), WIDE, heights, Mat::RedPaver);
    }
    let [low, high] = [STAIRS[0].0[1], STAIRS[1].0[0]].map(Vec2::from);
    m.floor(
        Model::band(low, high, WIDE),
        STAIRS[0].1[1],
        0.6,
        Mat::RedPaver,
        Mat::RedBrick,
    );
    for [a, b] in knee_walls() {
        let ground = map::ground((a + b) / 2.0);
        m.solid(Mat::RedBrick, Model::band(a, b, 0.24), ground - 0.4, ground + 0.5);
        m.show(Mat::Stone, Model::band(a, b, 0.28), ground + 0.5, ground + 0.56);
    }
}

pub fn draw(s: &mut Scene) {
    for (at, out) in BENCHES {
        outdoors::bench(s, at.into(), out.into(), Mat::Metal);
    }
    for (at, size) in SHRUBS {
        outdoors::shrub(s, at.into(), size, Mat::DarkLeaf);
    }
    for (y, wide) in [(0.2, 0.95), (1.3, 0.75), (2.4, 0.5)] {
        s.mat(Mat::DarkLeaf).cone(up(EVERGREEN, y), wide, 1.9);
    }
    // A sleeper across the path at each terrace.
    for (a, b) in outdoors::pieces(&line(&PATH), 1.7) {
        let across = (b - a).normalize().perp();
        let along = Vec3::new(across.x, 0.0, across.y);
        s.mat(Mat::Bark).block(up(a, 0.02), along, Vec3::new(1.6, 0.16, 0.15));
    }
    // The light: a tall pale pole with one lamp towards the car park.
    drum(
        s,
        C(0xb9bbb6),
        LIGHT.into(),
        (up(LIGHT, -0.3).y, 0.1),
        (up(LIGHT, 7.4).y, 0.06),
        8,
        0.0,
    );
    s.mat(Mat::Roof)
        .block(up(LIGHT, 7.4) + Vec3::X * 0.4, Vec3::X, Vec3::new(0.9, 0.06, 0.06));
    s.mat(Mat::Roof)
        .block(up(LIGHT, 7.4) + Vec3::X * 0.95, Vec3::X, Vec3::new(0.5, 0.12, 0.26));
    s.mat(Mat::LampPale)
        .block(up(LIGHT, 7.33) + Vec3::X * 0.95, Vec3::X, Vec3::new(0.36, 0.03, 0.2));
    // The hoop.
    let (foot, out) = (Vec2::from(HOOP.0), Vec2::from(HOOP.1).normalize());
    let (ahead, side) = (Vec3::new(out.x, 0.0, out.y), Vec3::new(out.perp().x, 0.0, out.perp().y));
    let base = Vec3::new(foot.x, LEVEL, foot.y);
    s.mat(Mat::Metal)
        .block(base + Vec3::Y * 1.6, side, Vec3::new(0.12, 3.4, 0.12));
    s.mat(Mat::Metal)
        .block(base + Vec3::Y * 3.25 + ahead * 0.45, ahead, Vec3::new(0.95, 0.09, 0.09));
    s.mat(Mat::Trim)
        .block(base + Vec3::Y * 3.45 + ahead * 0.95, side, Vec3::new(1.8, 1.05, 0.05));
    for (y, wide) in [(3.12, 0.6), (3.55, 0.6)] {
        s.mat(Mat::Charcoal)
            .block(base + Vec3::Y * y + ahead * 0.985, side, Vec3::new(wide, 0.05, 0.02));
    }
    let ring = base + Vec3::Y * 3.05 + ahead * 1.24;
    for i in 0..10 {
        let turn = Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 10.0);
        s.mat(Mat::Orange).block(
            ring + turn * Vec3::X * 0.23,
            turn * Vec3::Z,
            Vec3::new(0.15, 0.025, 0.025),
        );
        s.mat(Mat::Trim).block(
            ring + turn * Vec3::X * 0.18 - Vec3::Y * 0.2,
            turn * Vec3::Z,
            Vec3::new(0.012, 0.4, 0.012),
        );
    }
}
