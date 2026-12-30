//! What serves the building: the sunken yard of the sanctuary's machines with its wall and gate, the retaining wall before the lower
//! windows of the west wing, the brick steps up to the side door, and in the south the walled machines and the shed.

use super::*;
use sanctuary::level;

/// The yard: its inside, its floor, and the top of the wall round it.
const PIT: [f32; 4] = [25.3, 34.9, 7.95, 12.6];
pub const YARD: f32 = 25.0;
const COPING: f32 = 29.38;
const LAWN: f32 = 27.8;
/// The stairs down into it, along the south wall: the middle, where they end below and above, and half their width.
const STAIR: f32 = 34.2;
const STAIR_B: [f32; 2] = [8.6, 12.6];
const HALF: f32 = 0.6;

/// The gap before the lower windows: its floor, and its wall from east to west.
const GAP: f32 = 24.45;
const GAP_B: [f32; 2] = [16.7, 27.5];
const WALL: f32 = 39.7;

/// The flights of the brick steps: from `b` below to `b` above, and the heights there.
const FLIGHTS: [([f32; 2], [f32; 2]); 3] = [
    ([27.3, 25.6], [24.84, 25.7]),
    ([24.4, 22.4], [25.7, 26.73]),
    ([21.0, 18.8], [26.73, 27.52]),
];
const STEPS_A: f32 = 37.15;
const WIDE: f32 = 1.9;
/// The middles of the landings between them, and their heights.

const LAMPS: [[f32; 2]; 2] = [[35.6, 26.1], [35.7, 19.5]];

const SHED: [f32; 4] = [113.7, 118.6, 24.6, 31.8];
const EAVES: f32 = 26.4;
const RIDGE: f32 = 27.25;

pub const PAVED: &[(Mat, i32, [f32; 4])] = &[
    // South of the playground: brick from the drive to the shed, and the pale walk along the kerb.
    (Mat::RedPaver, 2, [112.4, 114.5, 32.4, 43.7]),
    (Mat::RedPaver, 2, [114.5, 116.4, 31.9, 34.2]),
    (Mat::Concrete, 3, [114.5, 119.0, 36.1, 37.9]),
    (Mat::Mulch, 1, [114.5, 119.4, 31.9, 36.1]),
];

/// Clipped shrubs: by the steps, by the yard and by the shed.
const SHRUBS: [([f32; 2], f32); 14] = [
    ([35.1, 25.1], 0.75),
    ([34.3, 23.2], 0.8),
    ([33.7, 21.4], 0.8),
    ([34.9, 21.9], 0.65),
    ([34.7, 20.1], 0.6),
    ([33.4, 25.4], 0.6),
    ([34.0, 27.0], 0.6),
    ([35.4, 14.6], 0.55),
    ([27.6, 15.6], 0.6),
    ([30.4, 15.7], 0.75),
    ([117.4, 33.0], 0.95),
    ([115.4, 35.3], 0.42),
    ([116.6, 35.2], 0.42),
    ([118.0, 35.0], 0.45),
];

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (outline(PIT), YARD),
        (outline([WALL + 0.1, 41.9, GAP_B[0], GAP_B[1]]), GAP),
    ]
}

pub fn build(m: &mut Model) {
    let [a0, a1, b0, b1] = PIT;
    m.floor(outline(PIT), YARD, 0.1, Mat::Concrete, Mat::Concrete);
    // The wall stands from the floor of the yard to well above the lawn, with the gate in it at the head of the stairs.
    let mut wall = |line: [[f32; 2]; 2], foot: f32, top: f32| brick_wall(m, &line, foot, top);
    wall([[a0 - 0.13, b0 + 0.13], [a0 - 0.13, b1 + 0.13]], YARD - 0.2, COPING);
    wall([[a1 + 0.13, b0 + 0.13], [a1 + 0.13, b1 + 0.13]], YARD - 0.2, COPING);
    wall(
        [[a0 + 0.13, b1 + 0.13], [STAIR - HALF - 0.13, b1 + 0.13]],
        YARD - 0.2,
        COPING,
    );
    m.solid(
        Mat::RedBrick,
        outline([STAIR - HALF, a1, b1 + 0.01, b1 + 0.25]),
        YARD - 0.2,
        LAWN,
    );
    m.edge(place(STAIR - HALF, b1 + 0.13), place(a1, b1 + 0.13), 0.12, LAWN, COPING);
    // Under the sanctuary's wall is the basement's, with its door, whose looks are guessed.
    m.solid(
        Mat::RedBrick,
        outline([a0, a1, b0 - 0.1, b0 + 0.04]),
        YARD - 0.2,
        level() - 0.1,
    );
    m.show(Mat::Trim, outline([26.3, 27.5, b0, b0 + 0.08]), YARD, YARD + 2.2);
    m.show(Mat::PaintGrey, outline([26.4, 27.4, b0, b0 + 0.1]), YARD, YARD + 2.1);
    outdoors::steps(
        m,
        place(STAIR, STAIR_B[0]),
        place(STAIR, STAIR_B[1]),
        HALF * 2.0,
        [YARD, LAWN],
        Mat::Concrete,
    );
    hold(m, [STAIR - HALF, STAIR_B[0], YARD], [STAIR - HALF, STAIR_B[1], LAWN]);
    for a in MACHINES {
        m.solid(
            Mat::Roof,
            outline([a - 0.5, a + 0.5, 10.4, 11.5]),
            YARD + 0.1,
            YARD + 1.45,
        );
    }

    // The retaining wall steps down with the bank.
    let parts = 9;
    for i in 0..parts {
        let [b, next] = [i, i + 1].map(|i| GAP_B[0] + (GAP_B[1] - GAP_B[0]) * i as f32 / parts as f32);
        let top = map::ground(place(WALL - 0.2, b)).max(map::ground(place(WALL - 0.2, next))) + 0.15;
        m.solid(
            Mat::RedBrick,
            outline([WALL - 0.1, WALL + 0.12, b, next]),
            GAP - 0.4,
            top - 0.06,
        );
        m.show(
            Mat::Stone,
            outline([WALL - 0.14, WALL + 0.16, b, next]),
            top - 0.06,
            top,
        );
        // Nobody falls over it.
        m.edge(place(WALL, b), place(WALL, next), 0.2, top, top + 1.0);
    }
    m.solid(
        Mat::RedBrick,
        outline([WALL + 0.12, 41.8, GAP_B[0] - 0.22, GAP_B[0]]),
        GAP - 0.4,
        27.95,
    );
    m.floor(
        outline([WALL + 0.1, 41.85, GAP_B[0], GAP_B[1]]),
        GAP,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );

    for ([below, above], heights) in FLIGHTS {
        outdoors::steps(
            m,
            place(STEPS_A, below),
            place(STEPS_A, above),
            WIDE,
            heights,
            Mat::RedPaver,
        );
    }
    let half = WIDE / 2.0;
    for pair in FLIGHTS.windows(2) {
        m.floor(
            outline([STEPS_A - half, STEPS_A + half, pair[1].0[0], pair[0].0[1]]),
            pair[0].1[1],
            0.6,
            Mat::RedPaver,
            Mat::RedBrick,
        );
    }
    for (from, to) in rail() {
        hold(m, from, to);
    }
    // The block of stone at the foot of the rail.
    let foot = map::ground(place(35.7, 27.7));
    for (i, deep) in [0.9f32, 0.6, 0.3].into_iter().enumerate() {
        let low = foot + 0.2 * i as f32;
        m.solid(
            Mat::Cobble,
            outline([35.35, 35.95, 27.4, 27.4 + deep]),
            low - 0.1,
            low + 0.2,
        );
    }
    for [a, b] in LAMPS {
        let post = yard::post(place(a, b), 0.15, 3.5);
        m.felt.push((post.plan, post.low, post.high));
    }
    // The side door under its flat canopy.
    let face = AXIS + 9.15;
    m.show(
        Mat::Trim,
        outline([36.6, 37.8, face - 0.02, face + 0.05]),
        level() - 0.1,
        level() + 2.25,
    );
    m.show(
        Mat::Putty,
        outline([36.72, 37.68, face, face + 0.07]),
        level() - 0.05,
        level() + 2.12,
    );
    m.show(
        Mat::Glass,
        outline([36.86, 37.54, face, face + 0.08]),
        level() + 1.1,
        level() + 1.95,
    );
    m.show(Mat::Trim, outline([35.7, 38.6, face - 0.02, 10.5]), 30.66, 30.9);

    // The tall chimney at the south end.
    let foot = map::ground(place(112.2, 27.4)) - 0.4;
    m.solid(Mat::OrangeBrick, outline([111.75, 112.65, 26.6, 28.2]), foot, 35.2);
    m.show(Mat::Stone, outline([111.68, 112.72, 26.53, 28.27]), 35.2, 35.35);

    // The machines by the playground behind their wall, and the gates between it and the shed.
    let ground = map::ground(place(109.0, 35.3));
    brick_wall(
        m,
        &[[105.4, 32.45], [105.4, 35.12], [112.2, 35.12], [112.2, 33.5]],
        ground - 0.4,
        ground + 1.62,
    );
    for a in [106.9, 109.1] {
        m.solid(
            Mat::Roof,
            outline([a - 0.5, a + 0.5, 33.5, 34.5]),
            ground,
            ground + 1.15,
        );
    }
    m.solid(
        Mat::Bark,
        Model::band(place(112.25, 33.3), place(113.5, 32.0), 0.07),
        ground,
        ground + 1.55,
    );
    let [a0, _, _, b1] = SHED;
    let foot = map::ground(place(a0, b1)) - 0.5;
    m.solid(Mat::RedBrick, outline(SHED), foot, EAVES - 0.05);
    let door = map::ground(place(115.4, b1 + 0.2)) + 0.03;
    m.show(
        Mat::Trim,
        outline([114.5, 116.3, b1, b1 + 0.05]),
        door - 0.1,
        door + 2.1,
    );
    for a in [114.6, 115.42] {
        m.show(Mat::PaleBlue, outline([a, a + 0.78, b1, b1 + 0.08]), door, door + 2.02);
        m.show(
            Mat::Steel,
            outline([
                a + if a < 115.0 { 0.68 } else { 0.05 },
                a + if a < 115.0 { 0.73 } else { 0.1 },
                b1,
                b1 + 0.13,
            ]),
            door + 0.95,
            door + 1.1,
        );
    }
    for ([a, b], size) in SHRUBS {
        shrub_felt(m, a, b, size);
    }
}

const MACHINES: [f32; 3] = [28.1, 29.7, 31.3];

/// The rail on the northern side of the brick steps.
fn rail() -> impl Iterator<Item = (Place, Place)> {
    let a = STEPS_A - WIDE / 2.0 + 0.05;
    let line: Vec<Place> = FLIGHTS
        .into_iter()
        .flat_map(|([below, above], [low, high])| [[a, below, low], [a, above, high]])
        .collect();
    (0..line.len() - 1).map(move |i| (line[i], line[i + 1]))
}

pub fn draw(s: &mut Scene) {
    let along = flat(BACK);
    // The gate: iron bars in a frame, shut.
    let b = PIT[3] + 0.13;
    for a in [STAIR - HALF + 0.04, PIT[1] - 0.04] {
        bar(s, 0x17181a, at([a, b, LAWN + 0.05]), at([a, b, COPING - 0.1]), 0.05);
    }
    for y in [LAWN + 0.12, LAWN + 0.9, COPING - 0.16] {
        bar(s, 0x17181a, at([STAIR - HALF, b, y]), at([PIT[1], b, y]), 0.035);
    }
    for i in 1..10 {
        let a = STAIR - HALF + (PIT[1] - STAIR + HALF) * i as f32 / 10.0;
        bar(s, 0x17181a, at([a, b, LAWN + 0.12]), at([a, b, COPING - 0.08]), 0.018);
    }
    railing(
        s,
        GALVANISED,
        [STAIR - HALF, STAIR_B[0], YARD],
        [STAIR - HALF, STAIR_B[1], LAWN],
    );
    let mut machine = |a: f32, b: f32, foot: f32, tall: f32| {
        let middle = at([a, b, foot]);
        s.mat(Mat::Concrete)
            .block(middle + Vec3::Y * 0.03, along, Vec3::new(1.25, 0.14, 1.25));
        s.mat(Mat::Charcoal)
            .block(middle + Vec3::Y * (tall + 0.01), along, Vec3::new(0.74, 0.03, 0.74));
        s.mat(Mat::Metal)
            .block(middle + Vec3::Y * (tall + 0.03), along, Vec3::new(0.2, 0.03, 0.2));
        for i in 0..8 {
            let y = 0.24 + (tall - 0.4) * i as f32 / 7.0;
            s.mat(Mat::Charcoal)
                .block(middle + Vec3::Y * y, along, Vec3::new(1.02, 0.03, 0.84));
        }
    };
    for a in MACHINES {
        machine(a, 10.95, YARD, 1.45);
    }
    let ground = map::ground(place(109.0, 35.3));
    for a in [106.9, 109.1] {
        machine(a, 34.0, ground, 1.15);
    }
    for (from, to) in rail() {
        railing(s, 0xc9ccca, from, to);
    }
    for [a, b] in LAMPS {
        outdoors::lantern(s, place(a, b));
    }
    for ([a, b], size) in SHRUBS {
        outdoors::shrub(s, place(a, b), size, Mat::DarkLeaf);
    }
    // The shed's green roof, and its gables with slats in the western one.
    let [a0, a1, b0, b1] = SHED;
    let ridge = (a0 + a1) / 2.0;
    let slope = (RIDGE - EAVES) / (ridge - a0);
    for (edge, out) in [(a0 - 0.3, -1.0), (a1 + 0.3, 1.0)] {
        let y = EAVES - slope * 0.3;
        let corners = [
            [edge, b0 - 0.3, y],
            [edge, b1 + 0.3, y],
            [ridge, b1 + 0.3, RIDGE],
            [ridge, b0 - 0.3, RIDGE],
        ]
        .map(at);
        let normal = (Vec3::Y + along * out * slope).normalize();
        s.mat(Mat::Copper).quad(corners, normal);
        s.mat(Mat::Trim).quad(corners.map(|p| p - Vec3::Y * 0.08), -normal);
        let [low, high] = [[edge, b1 + 0.3, y - 0.05], [ridge, b1 + 0.3, RIDGE - 0.05]].map(at);
        bar(s, 0xd8d6cd, low, high, 0.12);
    }
    for (b, out, mat) in [(b0, -1.0, Mat::RedBrick), (b1, 1.0, Mat::Putty)] {
        let corners = [[a0, b, EAVES - 0.05], [a1, b, EAVES - 0.05], [ridge, b, RIDGE - 0.06]].map(at);
        s.mat(mat).triangle(corners, flat(BACK.perp()) * out);
    }
    for i in 0..4 {
        let half = 0.95 - 0.22 * i as f32;
        s.mat(Mat::Charcoal).block(
            at([ridge, b1 + 0.02, EAVES + 0.16 + 0.13 * i as f32]),
            along,
            Vec3::new(half * 2.0, 0.05, 0.03),
        );
    }
}
