//! The way in at the north-west door: a landing with brick kerbs, two steps down to the brick walk and the crosswalk, and beside them
//! the ramp, which goes along the building past the gate of a walled corner. Grey rails go all along it.

use super::*;

/// How high the sill of the door is, the landing at its far end, and the pad before the gate.
pub const DOOR: f32 = 24.55;
const TURN: f32 = 24.42;
pub const PAD: f32 = 24.29;
const RAMP_END: f32 = 24.0;
const WALK: f32 = 23.97;
/// The middle of the ramp, and where it begins and ends.
const RAMP_B: f32 = 37.0;
const RAMP_A: [f32; 2] = [79.6, 73.0];

/// A place in the middle of the ramp.

fn height(a: f32) -> f32 {
    RAMP_END + (TURN - RAMP_END) * (a - RAMP_A[1]) / (RAMP_A[0] - RAMP_A[1])
}

pub const PAVED: &[(Mat, i32, [f32; 4])] = &[
    // The brick walk down to the crosswalk, the one at the lower end of the ramp, and the pale panel after it.
    (Mat::RedPaver, 2, [79.6, 82.3, 38.4, 43.9]),
    (Mat::RedPaver, 2, [70.7, 73.1, 36.2, 40.4]),
    (Mat::Paver, 2, [68.0, 70.7, 36.2, 38.4]),
    // Pine needles in the beds.
    (Mat::Mulch, 1, [73.1, 79.6, 37.7, 43.2]),
    (Mat::Mulch, 1, [82.3, 84.9, 32.6, 43.4]),
    (Mat::Mulch, 1, [73.4, 80.0, 32.6, 36.3]),
];

/// The rails: along the landing and down the steps, round the bed to the pad, from the pad along the ramp, and along its far side.
fn rails() -> [Place; 14] {
    [
        [82.2, 32.8, DOOR],
        [82.2, 36.3, TURN],
        [82.2, 37.6, TURN],
        [82.2, 38.5, WALK],
        [79.9, 32.8, DOOR],
        [79.9, 36.2, TURN],
        [78.3, 36.2, height(78.3)],
        [78.3, 34.2, PAD],
        [76.8, 34.9, PAD],
        [76.8, 36.25, height(76.8)],
        [73.0, 36.25, RAMP_END],
        [79.75, 38.5, WALK],
        [79.75, 37.7, TURN],
        [73.0, 37.72, RAMP_END],
    ]
}
/// Which of them are joined: each run is from and to one of the places.
const RUNS: [[usize; 2]; 4] = [[0, 3], [4, 7], [8, 10], [11, 13]];

fn runs() -> impl Iterator<Item = (Place, Place)> {
    let all = rails();
    RUNS.into_iter()
        .flat_map(move |[from, to]| (from..to).map(move |i| (all[i], all[i + 1])))
}

/// The shrubs: where, and how wide.
const SHRUBS: [([f32; 2], f32); 6] = [
    ([79.1, 33.2], 0.45),
    ([83.4, 33.5], 0.85),
    ([84.2, 35.4], 0.45),
    ([72.4, 34.4], 0.75),
    ([72.3, 32.8], 0.7),
    ([83.8, 37.0], 0.42),
];
/// The camellia at the corner of the wall.
const CAMELLIA: [f32; 2] = [77.3, 33.2];

pub fn build(m: &mut Model) {
    let deep = 0.8;
    m.ramp(
        place(81.05, 32.45),
        place(81.05, 36.3),
        2.1,
        DOOR,
        TURN,
        deep,
        Mat::Concrete,
        Mat::RedBrick,
    );
    m.floor(
        outline([79.6, 82.1, 36.3, 37.6]),
        TURN,
        deep,
        Mat::Concrete,
        Mat::RedBrick,
    );
    m.ramp(
        place(RAMP_A[0], RAMP_B),
        place(RAMP_A[1], RAMP_B),
        1.3,
        TURN,
        RAMP_END,
        deep,
        Mat::Concrete,
        Mat::RedBrick,
    );
    m.floor(
        outline([76.95, 78.15, 33.9, 36.35]),
        PAD,
        deep,
        Mat::Concrete,
        Mat::RedBrick,
    );
    outdoors::steps(
        m,
        place(80.95, 38.5),
        place(80.95, 37.6),
        2.5,
        [WALK, TURN],
        Mat::RedPaver,
    );
    // Bands of brick in the concrete.
    for plan in [[80.02, 82.08, 36.15, 36.45], [79.62, 82.08, 37.3, 37.58]] {
        m.show(Mat::RedPaver, outline(plan), TURN - 0.1, TURN + 0.012);
    }
    // Kerbs of brick under the rails and round the beds.
    for (plan, top) in [
        ([82.1, 82.35, 32.6, 37.6], TURN + 0.16),
        ([79.75, 80.0, 32.6, 36.3], TURN + 0.16),
        ([78.15, 78.4, 34.0, 36.3], TURN + 0.05),
        ([78.4, 79.75, 36.05, 36.3], TURN + 0.05),
        ([76.7, 76.95, 34.0, 36.3], PAD + 0.12),
        ([73.4, 76.7, 36.05, 36.3], PAD + 0.1),
    ] {
        m.show(Mat::RedBrick, outline(plan), 23.6, top);
    }
    m.show(Mat::Mulch, outline([78.4, 79.75, 33.9, 36.05]), 23.6, PAD);
    for (from, to) in runs() {
        hold(m, from, to);
    }
    // The walled corner. Its gate stays shut: what is behind it is not known.
    brick_wall(
        m,
        &[[73.2, 29.35], [73.2, 35.1], [76.0, 35.1], [76.0, 34.9]],
        23.4,
        25.9,
    );
    brick_wall(m, &[[76.0, 33.75], [76.0, 32.65]], 23.4, 25.9);
    m.solid(Mat::Maroon, outline([75.96, 76.04, 33.88, 34.77]), PAD - 0.2, 25.8);
    door_frame(m, 81.05, 0.965, 32.5, DOOR - 0.4, 26.86);
    for ([a, b], size) in SHRUBS {
        shrub_felt(m, a, b, size);
    }
    m.edge(
        place(CAMELLIA[0] - 0.1, CAMELLIA[1]),
        place(CAMELLIA[0] + 0.1, CAMELLIA[1]),
        0.2,
        23.5,
        26.5,
    );
}

pub fn draw(s: &mut Scene) {
    for (from, to) in runs() {
        railing(s, GALVANISED, from, to);
    }
    // Black iron on the gate.
    for i in 0..5 {
        let b = 33.98 + 0.17 * i as f32;
        bar(s, 0x141416, at([76.07, b, 24.7]), at([76.07, b, 25.65]), 0.02);
    }
    for y in [24.7, 25.2, 25.65] {
        bar(s, 0x141416, at([76.07, 33.94, y]), at([76.07, 34.7, y]), 0.025);
    }
    // The small panes over the doors.
    for i in 0..5 {
        let glass = at([80.4 + 0.325 * i as f32, 32.69, 27.02]);
        s.mat(Mat::Glass).block(glass, flat(BACK), Vec3::new(0.27, 0.18, 0.02));
    }
    for a in [79.25, 82.8] {
        wall_lantern(s, a, 32.5, 26.35);
    }
    for ([a, b], size) in SHRUBS {
        outdoors::shrub(s, place(a, b), size, Mat::DarkLeaf);
    }
    let foot = up(place(CAMELLIA[0], CAMELLIA[1]), -0.1);
    for i in 0..4 {
        let way = Quat::from_rotation_y(i as f32 * 1.57) * Vec3::X;
        bar(s, 0x6d5c4a, foot + way * 0.05, foot + way * 0.4 + Vec3::Y * 1.3, 0.05);
    }
    s.mat(Mat::DarkLeaf)
        .tuft(foot + Vec3::Y * 1.75, Vec3::new(0.95, 0.7, 0.95));
    myrtle(s, 75.6, 40.6, 5.5);
}
