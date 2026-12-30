//! The playground: a lawn and a bed of wood chips behind a green fence of wire mesh, with swings, a climbing frame with two slides,
//! a seesaw on a spring and a stone bench; and the door that leads out to it.

use super::*;

const NORTH: f32 = 85.0;
const SOUTH: f32 = 109.7;
const WEST: f32 = 42.2;
const HIGH: f32 = 1.2;
/// The gate, which stands open: from and to along `b`.
const GATE: [f32; 2] = [37.5, 38.75];
/// The middle of the door and the height of the landing before it, and where its steps end.
const DOOR: f32 = 98.5;
pub const STEP: f32 = 24.53;
const FOOT: f32 = 23.63;
const LANDING: [f32; 2] = [33.5, 34.9];

pub const PAVED: &[(Mat, i32, [f32; 4])] = &[
    (Mat::TanBrick, 1, [85.3, 109.5, 37.6, 42.0]),
    (Mat::TanBrick, 1, [98.6, 109.5, 35.3, 37.6]),
    (Mat::TanBrick, 1, [98.6, 105.3, 32.4, 35.3]),
    (Mat::RedPaver, 2, [82.3, 86.3, 37.5, 38.8]),
    (Mat::RedPaver, 2, [97.7, 99.3, 34.8, 36.1]),
    // Ivy under the round shrubs along the drive.
    (Mat::Ivy, 1, [85.0, 112.3, 42.2, 43.7]),
];

fn fence() -> [Vec<Vec2>; 2] {
    let line = |places: &[[f32; 2]]| places.iter().map(|&[a, b]| place(a, b)).collect();
    [
        line(&[[NORTH, 32.7], [NORTH, GATE[0]]]),
        line(&[[NORTH, GATE[1]], [NORTH, WEST], [SOUTH, WEST], [SOUTH, 35.3]]),
    ]
}

/// The open leaf of the gate.
fn leaf() -> [Vec2; 2] {
    [place(NORTH + 0.05, GATE[1] + 0.02), place(NORTH + 1.2, GATE[1] + 0.12)]
}

const SWINGS: f32 = 40.3;
const LEGS: [f32; 3] = [88.6, 92.0, 95.4];
/// The seats: where along the beam, and whether it is one for small children.
const SEATS: [(f32, bool); 4] = [(89.75, false), (90.85, false), (93.15, false), (94.25, true)];
const BEAM: f32 = 2.45;

const TOWER: [f32; 2] = [101.0, 39.9];
const SECOND: [f32; 2] = [103.5, 40.0];
const SEESAW: [f32; 2] = [103.6, 36.9];
const BENCH: [f32; 2] = [93.4, 32.75];
/// The round shrubs along the drive.
fn shrubs() -> impl Iterator<Item = (f32, f32)> {
    (0..9)
        .map(|i| (86.6 + 2.75 * i as f32, 0.5 + 0.06 * (i % 3) as f32))
        .filter(|(a, _)| (a - 95.0).abs() > 0.9 && (a - 102.6).abs() > 0.9)
}
const MYRTLES: [[f32; 2]; 3] = [[95.0, 42.9], [102.6, 42.9], [110.6, 41.4]];

pub fn build(m: &mut Model) {
    let deep = 0.95;
    m.floor(
        outline([DOOR - 0.75, DOOR + 0.75, 32.3, LANDING[0]]),
        STEP,
        deep,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The threshold, which meets the floor of the room.
    m.floor(
        outline([DOOR - 0.49, DOOR + 0.49, 32.05, 32.3]),
        STEP,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    outdoors::steps(
        m,
        place(DOOR, LANDING[1]),
        place(DOOR, LANDING[0]),
        1.5,
        [FOOT, STEP],
        Mat::Concrete,
    );
    for side in [-0.72, 0.72] {
        hold(m, [DOOR + side, 32.75, STEP], [DOOR + side, LANDING[0], STEP]);
        hold(m, [DOOR + side, LANDING[0], STEP], [DOOR + side, LANDING[1], FOOT]);
    }
    door_frame(m, DOOR, 0.435, 32.3, STEP - 0.2, 26.7);
    let stand = |m: &mut Model, plan: [f32; 4], tall: f32| {
        let y = map::ground(place(plan[0], plan[2]));
        m.felt.push((outline(plan), y - 0.4, y + tall));
    };
    for a in LEGS {
        for b in [SWINGS - 1.15, SWINGS + 1.15] {
            stand(m, [a - 0.07, a + 0.07, b - 0.07, b + 0.07], 1.9);
        }
    }
    for (a, _) in SEATS {
        stand(m, [a - 0.28, a + 0.28, SWINGS - 0.15, SWINGS + 0.15], 1.9);
    }
    // The climbing frame with its slides and ladders, which is one thing to walk round.
    stand(m, [100.3, 104.2, 39.3, 40.7], 3.0);
    stand(m, [100.2, 101.2, 37.3, 39.3], 1.6);
    stand(m, [104.2, 105.9, 38.4, 41.1], 1.5);
    stand(
        m,
        [SEESAW[0] - 0.75, SEESAW[0] + 0.75, SEESAW[1] - 0.35, SEESAW[1] + 0.35],
        0.8,
    );
    stand(m, [BENCH[0] - 0.65, BENCH[0] + 0.65, 32.3, BENCH[1] + 0.25], 0.5);
    for (a, size) in shrubs() {
        shrub_felt(m, a, 43.0, size);
    }
    for [a, b] in MYRTLES {
        stand(m, [a - 0.22, a + 0.22, b - 0.22, b + 0.22], 2.5);
    }
}

/// Wire mesh between two places on the ground: a tube on top, a wire at the foot, and wires that cross.
fn mesh(s: &mut Scene, from: Vec2, to: Vec2) {
    let (p, q) = (up(from, 0.0), up(to, 0.0));
    let long = from.distance(to);
    let on = |x: f32, y: f32| p.lerp(q, x / long) + Vec3::Y * y;
    bar(s, FENCE, on(0.0, HIGH), on(long, HIGH), 0.045);
    bar(s, FENCE, on(0.0, 0.06), on(long, 0.06), 0.012);
    let mut x = -HIGH;
    while x < long {
        let (a, b) = (x.max(0.0), (x + HIGH).min(long));
        if b - a > 0.03 {
            bar(s, FENCE, on(a, a - x), on(b, b - x), 0.008);
            bar(s, FENCE, on(a, HIGH - (a - x)), on(b, HIGH - (b - x)), 0.008);
        }
        x += 0.15;
    }
}

fn post(s: &mut Scene, p: Vec2, tall: f32, thick: f32) {
    bar(s, FENCE, up(p, -0.2), up(p, tall), thick);
    s.tinted(FENCE, |batch| batch.lantern(up(p, tall + 0.02), thick * 0.7));
}

pub fn draw(s: &mut Scene) {
    for line in fence() {
        for (p, q) in outdoors::pieces(&line, 2.6) {
            mesh(s, p, q);
            post(s, p, HIGH + 0.03, 0.06);
        }
        post(s, line[0], HIGH + 0.12, 0.09);
        post(s, line[line.len() - 1], HIGH + 0.12, 0.09);
    }
    let [hinge, end] = leaf();
    mesh(s, hinge, end);
    for p in [hinge, end] {
        bar(s, FENCE, up(p, 0.05), up(p, HIGH), 0.045);
    }
    // Black timber between the lawn and the chips.
    for w in [
        [[86.4, 37.6], [98.55, 37.6]],
        [[98.55, 37.6], [98.55, 36.2]],
        [[86.4, 37.6], [85.7, 39.2]],
        [[85.7, 39.2], [85.5, 41.9]],
        [[85.5, 41.95], [109.4, 41.95]],
        [[109.4, 41.95], [109.4, 35.4]],
    ] {
        for (p, q) in outdoors::pieces(&w.map(|[a, b]| place(a, b)), 2.4) {
            bar(s, 0x26231f, up(p, 0.05), up(q, 0.05), 0.15);
        }
    }
    swings(s);
    tower(s);
    // The seesaw: a coil, a beam that leans, and a round seat back at each end.
    let foot = up(place(SEESAW[0], SEESAW[1]), 0.0);
    let (along, across) = (flat(BACK), flat(BACK.perp()));
    for i in 0..5 {
        s.mat(Mat::Metal).block(
            foot + Vec3::Y * (0.05 + 0.07 * i as f32),
            along,
            Vec3::new(0.17, 0.03, 0.17),
        );
    }
    let lean = (along + Vec3::Y * 0.16).normalize();
    let above = (Vec3::Y - lean * lean.y).normalize();
    let middle = foot + Vec3::Y * 0.42;
    s.tinted(0x6b1f33, |batch| {
        batch.tilted_block(middle, lean, above, Vec3::new(1.2, 0.07, 0.22))
    });
    for side in [-1.0, 1.0] {
        s.tinted(0x6b1f33, |batch| {
            batch.tilted_block(
                middle + lean * side * 0.62 + above * 0.12,
                lean,
                above,
                Vec3::new(0.06, 0.36, 0.36),
            )
        });
        s.tinted(0x4fb3cf, |batch| {
            batch.tilted_block(
                middle + lean * side * 0.4 + above * 0.06,
                lean,
                above,
                Vec3::new(0.26, 0.05, 0.26),
            )
        });
        s.tinted(0xe9e6dc, |batch| {
            batch.tilted_block(
                middle + lean * side * 0.2 + above * 0.2,
                lean,
                above,
                Vec3::new(0.05, 0.32, 0.1),
            )
        });
        bar(
            s,
            0xe9e6dc,
            middle + lean * side * 0.2 + above * 0.3 - across * 0.18,
            middle + lean * side * 0.2 + above * 0.3 + across * 0.18,
            0.035,
        );
    }
    // The stone bench under the windows.
    let seat = up(place(BENCH[0], BENCH[1]), 0.0);
    s.mat(Mat::Stone)
        .block(seat + Vec3::Y * 0.42, along, Vec3::new(1.25, 0.09, 0.4));
    for side in [-0.42, 0.42] {
        s.mat(Mat::Stone)
            .block(seat + along * side + Vec3::Y * 0.15, along, Vec3::new(0.14, 0.5, 0.32));
    }
    for side in [-0.72, 0.72] {
        railing(s, 0xc9ccca, [DOOR + side, 32.75, STEP], [DOOR + side, LANDING[0], STEP]);
        railing(
            s,
            0xc9ccca,
            [DOOR + side, LANDING[0], STEP],
            [DOOR + side, LANDING[1], FOOT],
        );
    }
    for a in [DOOR - 1.05, DOOR + 1.05] {
        wall_lantern(s, a, 32.3, 26.2);
    }
    // Downpipes.
    for a in [94.0, 100.3, 108.3] {
        s.mat(Mat::Trim)
            .block(at([a, 32.36, 28.1]), along, Vec3::new(0.09, 8.6, 0.09));
    }
    for (a, size) in shrubs() {
        outdoors::shrub(s, place(a, 43.0), size, Mat::DarkLeaf);
    }
    for [a, b] in MYRTLES {
        myrtle(s, a, b, 6.5);
    }
}

fn swings(s: &mut Scene) {
    let steel = 0x2b3431;
    let ground = |a: f32, b: f32| up(place(a, b), 0.0);
    let y = map::ground(place(LEGS[1], SWINGS)) + BEAM;
    let beam = |a: f32| at([a, SWINGS, y]);
    bar(s, steel, beam(LEGS[0]), beam(LEGS[2]), 0.075);
    for a in LEGS {
        for b in [-1.15, 1.15] {
            // Each leg bends over into the beam.
            let knee = at([a, SWINGS + b * 0.3, y - 0.28]);
            bar(s, steel, ground(a, SWINGS + b) - Vec3::Y * 0.1, knee, 0.065);
            bar(s, steel, knee, beam(a), 0.065);
        }
    }
    let along = flat(BACK);
    for (a, small) in SEATS {
        let seat = ground(a, SWINGS) + Vec3::Y * if small { 0.55 } else { 0.48 };
        for side in [-0.23, 0.23] {
            bar(s, 0x6f7472, seat + along * side, beam(a) + along * side, 0.014);
            s.mat(Mat::Metal).block(
                beam(a) + along * side - Vec3::Y * 0.05,
                along,
                Vec3::new(0.05, 0.08, 0.05),
            );
        }
        if small {
            for (x, z, size) in [
                (0.0, -0.14, [0.42, 0.24, 0.03]),
                (0.0, 0.14, [0.42, 0.24, 0.03]),
                (-0.2, 0.0, [0.03, 0.24, 0.28]),
                (0.2, 0.0, [0.03, 0.24, 0.28]),
                (0.0, 0.0, [0.42, 0.03, 0.28]),
            ] {
                let lift = if x == 0.0 && z == 0.0 { 0.0 } else { 0.12 };
                s.mat(Mat::Rubber).block(
                    seat + along * x + flat(BACK.perp()) * z + Vec3::Y * lift,
                    along,
                    Vec3::from(size),
                );
            }
        } else {
            s.mat(Mat::Rubber)
                .block(seat - Vec3::Y * 0.04, along, Vec3::new(0.26, 0.02, 0.15));
            for side in [-1.0, 1.0] {
                bar(
                    s,
                    0x17181a,
                    seat + along * side * 0.12 - Vec3::Y * 0.04,
                    seat + along * side * 0.23 + Vec3::Y * 0.03,
                    0.03,
                );
            }
        }
    }
}

/// A trough from `from` down to `to`, with raised sides.
fn slide(s: &mut Scene, from: Vec3, to: Vec3, wide: f32) {
    let along = (to - from).normalize();
    let level = Vec3::new(along.x, 0.0, along.z).normalize();
    let above = (Vec3::Y - along * along.y).normalize();
    let side = level.cross(Vec3::Y);
    s.tinted(BEIGE, |batch| {
        batch.tilted_block(
            (from + to) / 2.0,
            along,
            above,
            Vec3::new(from.distance(to) + 0.04, 0.05, wide),
        );
        for k in [-1.0, 1.0] {
            batch.tilted_block(
                (from + to) / 2.0 + side * k * wide / 2.0 + above * 0.09,
                along,
                above,
                Vec3::new(from.distance(to) + 0.04, 0.2, 0.05),
            );
        }
    });
}

const BEIGE: u32 = 0xd8c9a0;
const POSTS: u32 = 0x1c3038;
const RED: u32 = 0x7a2238;

fn tower(s: &mut Scene) {
    let (along, west) = (flat(BACK), flat(BACK.perp()));
    let decks = [(TOWER, 1.25, 3.0), (SECOND, 1.0, 2.6)];
    for ([a, b], deck, tall) in decks {
        let foot = up(place(a, b), 0.0);
        s.tinted(0x4a2a30, |batch| {
            batch.block(foot + Vec3::Y * (deck - 0.04), along, Vec3::new(1.1, 0.08, 1.1))
        });
        for (x, z) in [(-0.55, -0.55), (0.55, -0.55), (0.55, 0.55), (-0.55, 0.55)] {
            let p = foot + along * x + west * z;
            bar(s, POSTS, p - Vec3::Y * 0.2, p + Vec3::Y * tall, 0.11);
        }
    }
    let first = up(place(TOWER[0], TOWER[1]), 1.25);
    let second = up(place(SECOND[0], SECOND[1]), 1.0);
    // The large slide towards the building, under an arch.
    slide(s, first - west * 0.55, up(place(100.45, 37.55), 0.22), 0.5);
    s.tinted(BEIGE, |batch| {
        for x in [-0.42, 0.42] {
            batch.block(
                first - west * 0.56 + along * x + Vec3::Y * 0.6,
                along,
                Vec3::new(0.24, 1.2, 0.08),
            );
        }
        batch.block(first - west * 0.56 + Vec3::Y * 1.32, along, Vec3::new(0.86, 0.26, 0.08));
        batch.block(first - west * 0.56 + Vec3::Y * 1.5, along, Vec3::new(0.5, 0.12, 0.08));
    });
    // The tunnel between the two decks, with three round windows on each side.
    let tunnel = [
        first + along * 0.55 + Vec3::Y * 0.42,
        second - along * 0.55 + Vec3::Y * 0.6,
    ];
    let run = (tunnel[1] - tunnel[0]).normalize();
    let above = (Vec3::Y - run * run.y).normalize();
    let middle = (tunnel[0] + tunnel[1]) / 2.0;
    s.tinted(BEIGE, |batch| {
        for (high, wide) in [(0.78, 0.44), (0.62, 0.66), (0.42, 0.8)] {
            batch.tilted_block(middle, run, above, Vec3::new(tunnel[0].distance(tunnel[1]), high, wide));
        }
    });
    for k in [-1.0, 0.0, 1.0] {
        s.tinted(0x2c2a26, |batch| {
            batch.tilted_block(middle + run * k * 0.36, run, above, Vec3::new(0.15, 0.17, 0.816))
        });
    }
    // Red bars round the decks, where nothing leads away.
    let mut fence = |from: Vec3, to: Vec3| {
        for y in [0.12, 0.85] {
            bar(s, RED, from + Vec3::Y * y, to + Vec3::Y * y, 0.04);
        }
        for i in 1..8 {
            let p = from.lerp(to, i as f32 / 8.0);
            bar(s, RED, p + Vec3::Y * 0.12, p + Vec3::Y * 0.85, 0.022);
        }
    };
    let corner = |deck: Vec3, x: f32, z: f32| deck + along * x + west * z;
    fence(corner(first, -0.55, -0.5), corner(first, -0.55, 0.5));
    fence(corner(second, -0.5, 0.55), corner(second, 0.5, 0.55));
    fence(corner(second, -0.5, -0.55), corner(second, 0.5, -0.55));
    // The small slide, which turns towards the building.
    let mut from = second + along * 0.55 - west * 0.28;
    for [a, b, y] in [[104.75, 39.55, 0.66], [105.3, 39.2, 0.4], [105.6, 38.6, 0.22]] {
        let to = up(place(a, b), y);
        slide(s, from, to, 0.42);
        from = to;
    }
    // Steps up to the second deck, with red rails, and a ladder at the back of the first.
    let (head, foot) = (second + along * 0.55 + west * 0.3, up(place(105.6, 40.75), 0.0));
    for i in 1..5 {
        s.tinted(0x4a2a30, |batch| {
            batch.block(foot.lerp(head, i as f32 / 5.0), along, Vec3::new(0.24, 0.05, 0.5))
        });
    }
    for z in [-0.27, 0.27] {
        bar(s, RED, foot + west * z, head + west * z, 0.06);
        bar(
            s,
            RED,
            foot + west * z + Vec3::Y * 0.7,
            head + west * z + Vec3::Y * 0.8,
            0.045,
        );
        bar(s, RED, foot + west * z, foot + west * z + Vec3::Y * 0.7, 0.045);
    }
    let (head, foot) = (first + west * 0.57, up(place(TOWER[0], 40.65), 0.0));
    for z in [-0.25, 0.25] {
        bar(s, RED, foot + along * z, head + along * z + Vec3::Y * 0.5, 0.05);
    }
    for i in 1..5 {
        let p = foot.lerp(head, i as f32 / 5.0);
        bar(s, RED, p - along * 0.25, p + along * 0.25, 0.035);
    }
}
