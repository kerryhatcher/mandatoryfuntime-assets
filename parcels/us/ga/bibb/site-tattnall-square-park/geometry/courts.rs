//! The pickleball courts: four fenced blocks with 26 courts, and one old practice court.

use super::{outdoors::fence, *};

/// Each block: its outline, and the middles of its courts. All courts run north to south.
struct Block {
    plan: &'static [[f32; 2]],
    courts: &'static [Vec2],
}

const BLOCKS: [Block; 4] = [
    Block {
        plan: &[
            [-1052.5, 1340.0],
            [-1051.0, 1338.5],
            [-1021.5, 1338.5],
            [-1020.0, 1340.0],
            [-1020.0, 1374.9],
            [-1052.5, 1374.9],
        ],
        courts: &[
            vec2(-1047.3, 1348.5),
            vec2(-1035.6, 1348.0),
            vec2(-1025.9, 1348.0),
            vec2(-1035.6, 1366.0),
            vec2(-1025.9, 1366.0),
        ],
    },
    Block {
        plan: &[
            [-1052.5, 1374.9],
            [-1020.0, 1374.9],
            [-1020.0, 1409.6],
            [-1021.5, 1411.0],
            [-1051.0, 1411.0],
            [-1052.5, 1409.6],
        ],
        courts: &[
            vec2(-1046.2, 1384.0),
            vec2(-1036.2, 1384.0),
            vec2(-1026.3, 1384.0),
            vec2(-1046.2, 1402.4),
            vec2(-1036.2, 1402.4),
            vec2(-1026.3, 1402.4),
        ],
    },
    Block {
        plan: &[
            [-1090.7, 1376.5],
            [-1089.2, 1375.0],
            [-1059.0, 1375.0],
            [-1057.5, 1376.5],
            [-1057.5, 1409.6],
            [-1059.0, 1411.0],
            [-1089.2, 1411.0],
            [-1090.7, 1409.6],
        ],
        courts: &[
            vec2(-1084.5, 1384.0),
            vec2(-1074.6, 1384.0),
            vec2(-1064.7, 1384.0),
            vec2(-1084.5, 1402.3),
            vec2(-1074.6, 1402.3),
            vec2(-1064.7, 1402.3),
        ],
    },
    Block {
        plan: &[
            [-1082.0, 1423.4],
            [-1080.6, 1422.0],
            [-1021.4, 1422.0],
            [-1020.0, 1423.4],
            [-1020.0, 1457.0],
            [-1021.4, 1458.4],
            [-1080.6, 1458.4],
            [-1082.0, 1457.0],
        ],
        courts: &[
            vec2(-1074.3, 1440.0),
            vec2(-1058.8, 1431.0),
            vec2(-1045.0, 1431.0),
            vec2(-1035.8, 1431.0),
            vec2(-1026.8, 1431.0),
            vec2(-1058.8, 1449.3),
            vec2(-1045.0, 1449.3),
            vec2(-1035.8, 1449.3),
            vec2(-1026.8, 1449.3),
        ],
    },
];

/// The gates, which stand open: the middle of each, and the way it is passed through.
pub const GATES: [(Vec2, Vec2); 6] = [
    (vec2(-1052.5, 1362.0), vec2(1.0, 0.0)),
    (vec2(-1052.5, 1393.2), vec2(1.0, 0.0)),
    (vec2(-1057.5, 1393.2), vec2(-1.0, 0.0)),
    (vec2(-1065.8, 1422.0), vec2(0.0, 1.0)),
    (vec2(-1037.1, 1422.0), vec2(0.0, 1.0)),
    (vec2(-1040.6, 1374.9), vec2(0.0, 1.0)),
];
const GATE_HALF: f32 = 0.9;
/// Half the size of a court, and how far from the net the kitchen goes.
const HALF: Vec2 = vec2(3.05, 6.7);
const KITCHEN: f32 = 2.13;
/// The blue practice court: its asphalt, and its net.
const PRACTICE: [f32; 4] = [-1093.4, 1422.8, -1087.0, 1445.0];
const PRACTICE_NET: f32 = 1434.0;
const HIGH: f32 = 3.0;

pub fn all() -> impl Iterator<Item = Vec2> {
    BLOCKS.iter().flat_map(|block| block.courts.iter().copied())
}

pub fn inside(p: Vec2, margin: f32) -> bool {
    BLOCKS.iter().any(|block| {
        contains(block.plan, p)
            || edges(block)
                .iter()
                .any(|(a, b)| map::distance_to_line(p, *a, *b) < margin)
    })
}

fn edges(block: &Block) -> Vec<(Vec2, Vec2)> {
    (0..block.plan.len())
        .map(|i| (block.plan[i].into(), block.plan[(i + 1) % block.plan.len()].into()))
        .collect()
}

/// The fences, each a straight run without the gates in it. Two blocks share the one between them.
fn fences() -> Vec<[Vec2; 2]> {
    let mut runs = Vec::new();
    for (n, block) in BLOCKS.iter().enumerate() {
        for (a, b) in edges(block) {
            if n == 1 && a.y < 1375.0 && b.y < 1375.0 {
                continue;
            }
            runs.extend(outdoors::with_gates(&[a, b], &GATES.map(|gate| gate.0), GATE_HALF));
        }
    }
    runs
}

/// Tall lights, at the edges of the blocks.
const LIGHTS: [Vec2; 12] = [
    vec2(-1041.4, 1339.2),
    vec2(-1020.7, 1357.0),
    vec2(-1041.2, 1375.6),
    vec2(-1020.7, 1393.2),
    vec2(-1041.2, 1410.3),
    vec2(-1079.6, 1375.7),
    vec2(-1069.6, 1410.3),
    vec2(-1089.9, 1393.2),
    vec2(-1052.0, 1422.7),
    vec2(-1052.0, 1457.7),
    vec2(-1031.3, 1457.7),
    vec2(-1020.7, 1440.2),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    for block in &BLOCKS {
        s.lay(tile, Mat::Sage, block.plan, 2);
    }
    let line = |s: &mut Scene, [x0, z0, x1, z1]: [f32; 4]| {
        s.lay(
            tile,
            Mat::WhitePaint,
            &rect([x0 - 0.04, z0 - 0.04, x1 + 0.04, z1 + 0.04]),
            4,
        )
    };
    for p in all() {
        let (low, high) = (p - HALF, p + HALF);
        for (z0, z1) in [(low.y, p.y - KITCHEN), (p.y + KITCHEN, high.y)] {
            s.lay(tile, Mat::BlueCloth, &rect([low.x, z0, high.x, z1]), 3);
            for z in [z0, z1] {
                line(s, [low.x, z, high.x, z]);
            }
            line(s, [p.x, z0, p.x, z1]);
        }
        for x in [low.x, high.x] {
            line(s, [x, low.y, x, high.y]);
        }
    }
    let [x0, z0, x1, z1] = PRACTICE;
    s.lay(tile, Mat::Asphalt, &rect(PRACTICE), 2);
    s.lay(tile, Mat::BlueCloth, &rect([x0 + 0.6, z0 + 2.0, x1 - 0.6, z1 - 2.0]), 3);
    for z in [z0 + 2.0, PRACTICE_NET - 3.0, PRACTICE_NET + 3.0, z1 - 2.0] {
        line(s, [x0 + 0.6, z, x1 - 0.6, z]);
    }
}

pub fn draw(s: &mut Scene) {
    let practice = vec2((PRACTICE[0] + PRACTICE[2]) / 2.0, PRACTICE_NET);
    for p in all().chain([practice]) {
        let batch = s.mat(Mat::Charcoal);
        for i in 0..=22 {
            batch.block(
                up(p + Vec2::X * (i as f32 * 0.3 - 3.3), 0.45),
                Vec3::X,
                Vec3::new(0.012, 0.8, 0.012),
            );
        }
        for k in 0..5 {
            batch.block(up(p, 0.1 + k as f32 * 0.16), Vec3::X, Vec3::new(6.6, 0.012, 0.012));
        }
        s.mat(Mat::Trim).block(up(p, 0.88), Vec3::X, Vec3::new(6.6, 0.06, 0.03));
        for side in [-3.33, 3.33] {
            s.mat(Mat::Metal)
                .block(up(p + Vec2::X * side, 0.47), Vec3::X, Vec3::new(0.07, 0.95, 0.07));
        }
    }
    for line in fences() {
        fence(s, &line, HIGH, (0.4, 0.012), Mat::Metal);
        // The mesh, as two more level wires.
        for (a, b) in outdoors::pieces(&line, 2.4) {
            for y in [0.8, 1.5, 2.2] {
                let (from, to) = (up(a, y), up(b, y));
                let along = (to - from).normalize();
                s.mat(Mat::Metal).tilted_block(
                    (from + to) / 2.0,
                    along,
                    (Vec3::Y - along * along.y).normalize(),
                    Vec3::new(from.distance(to), 0.014, 0.014),
                );
            }
        }
    }
    for p in LIGHTS {
        s.mat(Mat::Metal).block(up(p, 3.5), Vec3::X, Vec3::new(0.14, 7.0, 0.14));
        s.mat(Mat::Metal).block(up(p, 7.0), Vec3::X, Vec3::new(1.5, 0.08, 0.1));
        for side in [-0.7, 0.7] {
            s.mat(Mat::Metal)
                .block(up(p + Vec2::X * side, 7.02), Vec3::X, Vec3::new(0.5, 0.12, 0.4));
            s.mat(Mat::LampPale)
                .block(up(p + Vec2::X * side, 6.945), Vec3::X, Vec3::new(0.42, 0.03, 0.32));
        }
    }
}
