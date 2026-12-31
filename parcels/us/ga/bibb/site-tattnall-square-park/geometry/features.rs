//! The stone bridge, the rings of stones and stumps, the playground and the field.

use super::{outdoors::shrub, *};

/// The wall round the patio beside the pavilion.
pub const PATIO: [Vec2; 6] = [
    vec2(-1066.4, 1495.6),
    vec2(-1063.6, 1496.6),
    vec2(-1060.8, 1496.0),
    vec2(-1058.8, 1494.0),
    vec2(-1058.4, 1491.4),
    vec2(-1059.4, 1489.0),
];
/// The stretch of the north-west walk that crosses the rain garden.
const BRIDGE: [Vec2; 2] = [vec2(-1183.2, 1328.4), vec2(-1175.6, 1337.2)];
/// The rain garden, on both sides of the bridge.
const GARDEN: [&[[f32; 2]]; 2] = [
    &[
        [-1177.6, 1332.0],
        [-1175.6, 1327.0],
        [-1172.0, 1324.6],
        [-1168.4, 1326.0],
        [-1167.6, 1330.0],
        [-1169.6, 1333.6],
        [-1174.0, 1335.0],
    ],
    &[
        [-1181.6, 1332.8],
        [-1185.6, 1332.0],
        [-1188.0, 1335.0],
        [-1186.6, 1339.0],
        [-1182.4, 1340.6],
        [-1178.8, 1337.6],
    ],
];
const COUNCIL: (Vec2, f32) = (vec2(-1088.8, 1286.3), 4.3);
const STUMPS: (Vec2, f32) = (vec2(-1185.0, 1401.0), 4.6);
/// The beds of wood chips.
const CHIPS: [(Vec2, f32, f32); 3] = [
    (vec2(-1046.0, 1479.0), 8.6, 8.6),
    (vec2(-1045.0, 1496.6), 7.0, 7.0),
    (vec2(-1028.6, 1490.0), 6.6, 7.6),
];
const SWINGS: [(Vec2, Vec2); 2] = [
    (vec2(-1048.8, 1495.2), vec2(-1041.2, 1498.0)),
    (vec2(-1029.8, 1486.4), vec2(-1028.0, 1493.6)),
];
/// Modernized Tattnall Square Park playground towers: position, deck height, roof height (IMG_0433, IMG_4448).
const DECKS: [(Vec2, f32, f32); 3] = [
    (vec2(-1048.6, 1476.4), 1.35, 3.05),
    (vec2(-1045.8, 1478.6), 1.65, 0.0),
    (vec2(-1043.0, 1480.8), 2.15, 3.95),
];
/// Dual-height teal cast-metal pedestal drinking fountains with dog bowls along the walks (IMG_6757, IMG_6474).
const DRINKING_FOUNTAINS: [Vec2; 3] = [
    vec2(-1056.8, 1476.5),
    vec2(-1078.0, 1368.0),
    vec2(-1026.5, 1354.0),
];
const GOALS: [(Vec2, f32); 2] = [(vec2(-1147.5, 1526.0), 1.0), (vec2(-1092.9, 1523.0), -1.0)];
const BOULDERS: [(Vec2, f32); 8] = [
    (vec2(-1016.4, 1296.0), 0.7),
    (vec2(-1017.8, 1297.0), 0.5),
    (vec2(-1100.8, 1331.0), 0.6),
    (vec2(-1052.0, 1334.8), 0.6),
    (vec2(-1239.0, 1291.0), 0.7),
    (vec2(-1240.0, 1414.0), 0.6),
    (vec2(-1062.0, 1462.0), 0.5),
    (vec2(-1213.0, 1507.0), 0.6),
];

fn parapets() -> [[Vec2; 2]; 2] {
    let side = (BRIDGE[1] - BRIDGE[0]).normalize().perp();
    [-1.45, 1.45].map(|aside| BRIDGE.map(|p| p + side * aside))
}

/// Stones in a ring, but for a gap: where each is.
fn ring_of((at, r): (Vec2, f32), count: usize, from: f32, to: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |i| at + Vec2::from_angle(from + (to - from) * i as f32 / (count - 1) as f32) * r)
}

fn seats() -> Vec<Vec2> {
    ring_of((COUNCIL.0, COUNCIL.1 + 1.6), 7, -0.5, 1.9).collect()
}

fn stumps() -> Vec<Vec2> {
    ring_of(STUMPS, 13, 0.3, 5.8).collect()
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for garden in GARDEN {
        s.lay(tile, Mat::Mulch, garden, 1);
    }
    s.lay(tile, Mat::Cobble, &Model::band(BRIDGE[0], BRIDGE[1], 2.6), 3);
    s.lay(tile, Mat::Putty, &round(COUNCIL.0, COUNCIL.1, 24), 1);
    s.lay(tile, Mat::Dirt, &round(COUNCIL.0, COUNCIL.1 - 0.5, 24), 2);
    s.lay(tile, Mat::Mulch, &round(STUMPS.0, STUMPS.1 + 0.8, 20), 1);
    for (at, wide, deep) in CHIPS {
        let edge = |grow: f32| -> Vec<[f32; 2]> {
            round(Vec2::ZERO, 1.0, 28)
                .iter()
                .map(|p| [at.x + p[0] * (wide + grow), at.y + p[1] * (deep + grow)])
                .collect()
        };
        s.lay(tile, Mat::Concrete, &edge(1.15), 2);
        s.lay(tile, Mat::Mulch, &edge(0.0), 3);
    }
    s.lay(
        tile,
        Mat::RedPaver,
        &[
            [-1066.2, 1495.4],
            [-1063.6, 1496.4],
            [-1060.8, 1495.8],
            [-1058.9, 1494.0],
            [-1058.5, 1491.4],
            [-1059.4, 1489.2],
            [-1062.8, 1488.4],
            [-1068.8, 1492.8],
        ],
        2,
    );
    // Bare earth where the grass of the field is worn away.
    for (x, z, wide, deep) in [
        (-1144.0, 1526.0, 3.0, 5.0),
        (-1096.0, 1523.0, 3.0, 5.0),
        (-1120.0, 1500.0, 9.0, 4.0),
        (-1108.0, 1512.0, 6.0, 3.0),
    ] {
        let worn: Vec<[f32; 2]> = round(Vec2::ZERO, 1.0, 14)
            .iter()
            .map(|p| [x + p[0] * wide, z + p[1] * deep])
            .collect();
        s.lay(tile, Mat::Dirt, &worn, 1);
    }
    s.lay(tile, Mat::Concrete, &PAD, 1);
}

/// The slab under the pavilion.
const PAD: [[f32; 2]; 4] = [
    [-1076.6, 1482.5],
    [-1069.4, 1492.5],
    [-1063.2, 1488.1],
    [-1070.6, 1478.0],
];

pub fn draw(s: &mut Scene) {
    // The bridge's rubble walls, higher in the middle.
    for line in parapets() {
        let pieces = outdoors::pieces(&line, 0.42);
        let count = pieces.len() as f32;
        for (i, (a, b)) in pieces.into_iter().enumerate() {
            let along = (b - a).normalize();
            let high = 0.55 + 0.3 * ((i as f32 + 0.5) / count * std::f32::consts::PI).sin();
            s.mat(Mat::Cobble).block(
                up((a + b) / 2.0, high / 2.0 - 0.3),
                Vec3::new(along.x, 0.0, along.y),
                Vec3::new(0.44, high + 0.6, 0.4),
            );
            for k in 0..3 {
                let side = (k as f32 - 1.0) * 0.17;
                boulder(
                    s,
                    (a + b) / 2.0 + along.perp() * side,
                    high * (0.45 + 0.25 * (k % 2) as f32),
                    0.2,
                );
            }
            boulder(s, (a + b) / 2.0, high, 0.26);
        }
    }
    for garden in GARDEN {
        for i in 0..garden.len() {
            let (a, b) = (Vec2::from(garden[i]), Vec2::from(garden[(i + 1) % garden.len()]));
            let count = (a.distance(b) / 0.6) as usize;
            for k in 0..count {
                let p = a.lerp(b, k as f32 / count as f32);
                if from_line(p, &BRIDGE) > 2.0 {
                    boulder(s, p, 0.08, 0.3);
                }
            }
        }
        let middle = garden.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / garden.len() as f32;
        for i in 0..16 {
            let p = middle + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 0.7;
            if from_line(p, &BRIDGE) > 2.0 {
                shrub(
                    s,
                    p,
                    0.2 + 0.04 * (i % 3) as f32,
                    if i % 3 == 0 { Mat::Ivy } else { Mat::FreshLeaf },
                );
            }
        }
    }
    for p in ring_of(COUNCIL, 34, 0.0, std::f32::consts::TAU) {
        boulder(s, p, 0.02, 0.24);
    }
    for p in seats() {
        boulder(s, p, 0.25, 0.55);
    }
    for (p, r) in BOULDERS {
        boulder(s, p, r * 0.3, r);
    }
    for p in stumps() {
        let y = map::ground(p);
        lathe(s, M(Mat::Bark), [p.x, p.y], &[(y - 0.1, 0.27), (y + 0.4, 0.24)], 9, 0.0);
        lathe(
            s,
            M(Mat::Pine),
            [p.x, p.y],
            &[(y + 0.4, 0.21), (y + 0.41, 0.21)],
            9,
            0.0,
        );
    }
    // Terracotta-orange steel A-frame swing sets matching IMG_0433.
    const ORANGE_STEEL: Ink = C(0xc95a32);
    for (a, b) in SWINGS {
        let level = (b - a).normalize();
        let along = Vec3::new(level.x, 0.0, level.y);
        let across = Vec3::new(-level.y, 0.0, level.x);
        let top = 2.55;
        ink(s, ORANGE_STEEL, |batch| {
            batch.block(
                (up(a, top) + up(b, top)) / 2.0,
                along,
                Vec3::new(a.distance(b), 0.1, 0.1),
            );
            for p in [a, b] {
                for lean in [-0.75, 0.75] {
                    let (from, to) = (up(p, 0.0) + across * lean, up(p, top));
                    let way = (to - from).normalize();
                    batch.tilted_block(
                        (from + to) / 2.0,
                        way,
                        along,
                        Vec3::new(from.distance(to), 0.09, 0.09),
                    );
                }
            }
        });
        for i in 0..4 {
            let p = a.lerp(b, (i as f32 + 0.5) / 4.0);
            for side in [-0.24, 0.24] {
                s.mat(Mat::Metal)
                    .block(up(p + level * side, 1.48), along, Vec3::new(0.015, 2.0, 0.015));
            }
            s.mat(Mat::Charcoal)
                .block(up(p, 0.47), along, Vec3::new(0.5, 0.04, 0.18));
        }
    }

    // Modernized charcoal-slate steel & terracotta-orange play structure with twin dome canopies,
    // double straight slides, wavy front slide, and curved enclosed tube slide (IMG_0433, IMG_4448).
    const SLATE_POST: Ink = C(0x3c434a);
    const SLATE_CANOPY: Ink = C(0x6b747d);
    const SILVER_SLIDE: Ink = C(0x8e959c);
    const TUBE_SLIDE: Ink = C(0x4e555c);
    for (p, deck_h, roof_h) in DECKS {
        let y = map::ground(p);
        let post_top = if roof_h > 0.0 { roof_h } else { deck_h + 1.15 };
        for (dx, dz) in [(-0.92, -0.92), (0.92, -0.92), (0.92, 0.92), (-0.92, 0.92)] {
            cube(
                s,
                SLATE_POST,
                [p.x + dx - 0.06, p.x + dx + 0.06],
                [y - 0.2, y + post_top],
                [p.y + dz - 0.06, p.y + dz + 0.06],
            );
        }
        // Dark steel perforated platform deck & terracotta-orange guard panels.
        cube(
            s,
            SLATE_POST,
            [p.x - 0.96, p.x + 0.96],
            [y + deck_h - 0.08, y + deck_h + 0.05],
            [p.y - 0.96, p.y + 0.96],
        );
        for dz in [-0.94_f32, 0.94] {
            cube(
                s,
                ORANGE_STEEL,
                [p.x - 0.86, p.x + 0.86],
                [y + deck_h + 0.05, y + deck_h + 0.72],
                [p.y + dz - 0.04, p.y + dz + 0.04],
            );
            cube(
                s,
                SLATE_POST,
                [p.x - 0.92, p.x + 0.92],
                [y + deck_h + 0.72, y + deck_h + 0.96],
                [p.y + dz - 0.03, p.y + dz + 0.03],
            );
        }
        if roof_h > 0.0 {
            // Scalloped slate-grey dome canopy roof.
            ink(s, SLATE_CANOPY, |b| {
                b.cone(Vec3::new(p.x, y + roof_h - 0.08, p.y), 1.48, 0.78);
            });
        }
    }
    // Connecting charcoal bridge spans between the three decks.
    for (a, b, h) in [
        (DECKS[0].0, DECKS[1].0, 1.48),
        (DECKS[1].0, DECKS[2].0, 1.88),
    ] {
        let from = up(a, h);
        let to = up(b, h);
        let along = (to - from).normalize();
        let side = along.cross(Vec3::Y).normalize();
        ink(s, SLATE_POST, |batch| {
            batch.tilted_block(
                (from + to) * 0.5,
                along,
                side.cross(along),
                Vec3::new(from.distance(to), 0.12, 1.1),
            );
        });
    }
    // Twin parallel straight silver slides off the left deck + wavy front slide off the tall tower.
    for (a, b, h_start) in [
        (vec2(-1049.4, 1475.8), vec2(-1051.6, 1473.6), 1.35_f32),
        (vec2(-1048.4, 1474.9), vec2(-1050.6, 1472.7), 1.35_f32),
        (vec2(-1043.6, 1479.8), vec2(-1046.5, 1474.8), 2.15_f32),
    ] {
        let (from, to) = (up(a, h_start), up(b, 0.25));
        let along = (to - from).normalize();
        let side = along.cross(Vec3::Y).normalize();
        ink(s, SILVER_SLIDE, |batch| {
            batch.tilted_block(
                (from + to) * 0.5,
                along,
                side.cross(along),
                Vec3::new(from.distance(to), 0.08, 0.58),
            );
            for edge in [-0.28_f32, 0.28] {
                batch.tilted_block(
                    (from + to) * 0.5 + side * edge + Vec3::Y * 0.12,
                    along,
                    side.cross(along),
                    Vec3::new(from.distance(to), 0.24, 0.055),
                );
            }
        });
    }
    // Large curved enclosed charcoal-grey tube slide sweeping out from the tall tower (IMG_0433).
    let tube_pts = [
        up(vec2(-1042.1, 1480.8), 2.35),
        up(vec2(-1040.5, 1481.4), 2.10),
        up(vec2(-1039.2, 1482.5), 1.55),
        up(vec2(-1038.6, 1483.9), 0.92),
        up(vec2(-1038.8, 1485.1), 0.42),
    ];
    for w in tube_pts.windows(2) {
        let (p0, p1) = (w[0], w[1]);
        let along = (p1 - p0).normalize();
        let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
        ink(s, TUBE_SLIDE, |batch| {
            batch.tilted_block(
                (p0 + p1) * 0.5,
                along,
                side.cross(along),
                Vec3::new(p0.distance(p1) + 0.18, 0.78, 0.78),
            );
        });
    }
    // Teal-green cast-metal pedestal drinking fountains with ground-level dog bowls (IMG_6757).
    const FOUNTAIN_TEAL: Ink = C(0x3a6462);
    for p in DRINKING_FOUNTAINS {
        let y = map::ground(p);
        lathe(s, FOUNTAIN_TEAL, [p.x, p.y], &[(y - 0.15, 0.15), (y + 1.05, 0.13)], 10, 0.0);
        // Upper drinking basin arm.
        let arm_hi = p + vec2(0.28, 0.0);
        lathe(s, FOUNTAIN_TEAL, [arm_hi.x, arm_hi.y], &[(y + 0.86, 0.16), (y + 0.98, 0.18)], 10, 0.0);
        // Lower accessible basin arm.
        let arm_lo = p + vec2(-0.28, 0.0);
        lathe(s, FOUNTAIN_TEAL, [arm_lo.x, arm_lo.y], &[(y + 0.62, 0.16), (y + 0.74, 0.18)], 10, 0.0);
        // Ground-level pet bowl beside pedestal base.
        let bowl = p + vec2(0.0, 0.30);
        lathe(s, FOUNTAIN_TEAL, [bowl.x, bowl.y], &[(y - 0.05, 0.14), (y + 0.11, 0.16)], 10, 0.0);
    }
    // Goals of white pipe.
    for (p, back) in GOALS {
        for z in [-3.6, 3.6] {
            s.mat(Mat::Trim)
                .block(up(p + Vec2::Y * z, 1.2), Vec3::X, Vec3::new(0.1, 2.4, 0.1));
            let (from, to) = (up(p + Vec2::Y * z, 2.4), up(p + vec2(-back * 1.6, z), 0.05));
            let along = (to - from).normalize();
            s.mat(Mat::Trim).tilted_block(
                (from + to) / 2.0,
                along,
                Vec3::Z,
                Vec3::new(from.distance(to), 0.06, 0.06),
            );
        }
        s.mat(Mat::Trim).block(up(p, 2.42), Vec3::Z, Vec3::new(7.3, 0.1, 0.1));
        s.mat(Mat::Trim)
            .block(up(p + Vec2::X * -back * 1.6, 0.05), Vec3::Z, Vec3::new(7.3, 0.06, 0.06));
    }
}
