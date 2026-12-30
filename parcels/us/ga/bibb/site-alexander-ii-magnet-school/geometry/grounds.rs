//! The forecourt, the covered walk to the car park, the courts and the playgrounds.

use glam::IVec2;

use super::{
    outdoors::{bench, fence, lantern, shrub, up},
    *,
};

/// The covered walk, from the south wing round the edge of the car park to the gymnasium.
const COVERED: &[Vec2] = &[
    vec2(-927.9, 1383.6),
    vec2(-920.6, 1383.7),
    vec2(-919.8, 1379.0),
    vec2(-917.6, 1375.2),
    vec2(-914.0, 1372.2),
    vec2(-909.6, 1370.6),
];
const COVERED_SOUTH: &[Vec2] = &[vec2(-920.6, 1383.7), vec2(-920.6, 1393.2)];
const PLAYGROUND: &[[f32; 2]] = &[
    [-914.6, 1310.2],
    [-884.6, 1310.2],
    [-884.2, 1335.6],
    [-894.4, 1335.4],
    [-898.4, 1339.2],
    [-902.8, 1338.4],
    [-911.6, 1332.6],
    [-915.6, 1328.6],
    [-915.8, 1324.0],
];
const SMALL_PLAYGROUND: &[[f32; 2]] = &[
    [-898.0, 1350.0],
    [-890.0, 1347.6],
    [-883.6, 1347.4],
    [-883.2, 1364.6],
    [-886.2, 1369.2],
    [-886.8, 1362.2],
    [-896.0, 1361.6],
    [-898.0, 1361.2],
];
/// The shade sails: middle, half their size, how far they are turned, and height.
const SAILS: [(Vec2, f32, f32, f32); 4] = [
    (vec2(-912.8, 1328.4), 2.3, 0.4, 3.2),
    (vec2(-890.6, 1344.4), 1.9, 0.0, 3.0),
    (vec2(-892.4, 1358.0), 3.2, 0.0, 3.6),
    (vec2(-889.9, 1366.8), 1.9, 0.0, 3.0),
];
/// Two frames of swings: their ends.
const SWINGS: [(Vec2, Vec2); 2] = [
    (vec2(-909.4, 1315.6), vec2(-900.8, 1315.8)),
    (vec2(-910.4, 1323.0), vec2(-905.6, 1323.7)),
];
/// The black fence round the playgrounds and along the street behind.
const FENCES: [&[Vec2]; 3] = [
    &[
        vec2(-914.6, 1310.2),
        vec2(-915.8, 1324.0),
        vec2(-915.6, 1328.6),
        vec2(-911.6, 1332.6),
        vec2(-906.4, 1336.0),
    ],
    &[
        vec2(-914.6, 1310.2),
        vec2(-884.4, 1310.2),
        vec2(-883.2, 1347.0),
        vec2(-883.0, 1365.0),
        vec2(-886.6, 1369.4),
        vec2(-894.8, 1369.4),
        vec2(-896.2, 1368.0),
        vec2(-896.2, 1362.2),
    ],
    &[vec2(-898.0, 1361.2), vec2(-898.0, 1350.2)],
];
const BENCHES: [(Vec2, Vec2); 2] = [
    (vec2(-986.8, 1350.6), vec2(-1.0, 0.0)),
    (vec2(-986.8, 1359.8), vec2(-1.0, 0.0)),
];
const URNS: [Vec2; 2] = [vec2(-983.3, 1353.95), vec2(-983.3, 1356.45)];
const LAMP: Vec2 = vec2(-988.2, 1361.4);
/// Machines in the two service yards, with their heights.
const MACHINES: [([f32; 4], f32); 4] = [
    ([-937.2, 1338.2, -928.2, 1341.6], 2.1),
    ([-923.4, 1336.0, -919.2, 1338.6], 1.8),
    ([-935.6, 1369.8, -932.8, 1372.4], 2.2),
    ([-932.0, 1390.4 + 7.0, -930.0, 1399.6], 1.6),
];

/// Where the posts of the covered walk stand.
fn posts() -> Vec<Vec2> {
    [COVERED, COVERED_SOUTH]
        .into_iter()
        .flat_map(|line| outdoors::pieces(line, 3.4))
        .flat_map(|(a, b)| {
            let side = (b - a).normalize().perp() * 1.0;
            let mid = (a + b) / 2.0;
            [mid + side, mid - side]
        })
        .collect()
}

fn sail_posts() -> impl Iterator<Item = (Vec2, f32)> {
    SAILS.into_iter().flat_map(|(at, half, turn, tall)| {
        (0..4).map(move |i| {
            (
                at + Vec2::from_angle(turn + (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2) * half * 1.41,
                if i % 2 == 0 { tall } else { tall - 0.6 },
            )
        })
    })
}

pub fn build(m: &mut Model) {
    for (line, y) in [(COVERED, 0.0), (COVERED_SOUTH, 0.03)] {
        for (a, b) in outdoors::pieces(line, 3.4) {
            let top = map::ground(a).max(map::ground(b)) + 2.75 + y;
            let along = (b - a).normalize() * 0.4;
            m.show(Mat::PaintGrey, Model::band(a - along, b + along, 2.7), top, top + 0.14);
        }
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let concrete = Mat::Concrete;
    s.lay(tile, concrete, &rect([-990.6, 1341.0, -982.3, 1362.0]), 2);
    s.lay(tile, Mat::RedPaver, &rect([-991.9, 1350.6, -990.6, 1359.6]), 2);
    s.lay(tile, concrete, &rect([-994.0, 1350.6, -991.9, 1359.6]), 1);
    s.lay(tile, concrete, &rect([-928.0, 1311.0, -915.9, 1339.0]), 1);
    for (plan, line) in [
        ([-922.8, 1312.6, -916.8, 1322.0], [-922.0, 1313.4, -917.6, 1319.6]),
        ([-924.2, 1329.2, -918.4, 1335.0], [-923.6, 1330.8, -918.8, 1334.6]),
    ] {
        s.lay(tile, Mat::Asphalt, &rect(plan), 2);
        let [x0, z0, x1, z1] = line;
        let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        for mark in [
            [x0, z0, x1, z0],
            [x0, z1, x1, z1],
            [x0, z0, x0, z1],
            [x1, z0, x1, z1],
            [xm, z0, xm, z1],
            [x0, zm, x1, zm],
        ] {
            s.lay(
                tile,
                Mat::WhitePaint,
                &rect([mark[0] - 0.04, mark[1] - 0.04, mark[2] + 0.04, mark[3] + 0.04]),
                3,
            );
        }
    }
    s.lay(tile, Mat::Mulch, PLAYGROUND, 1);
    s.lay(tile, Mat::Mulch, SMALL_PLAYGROUND, 1);
    s.lay(tile, concrete, &rect([-906.6, 1339.4, -898.4, 1361.0]), 1);
    s.lay(tile, concrete, &rect([-896.0, 1361.8, -887.0, 1369.2]), 2);
    // The car park, with its lines and islands.
    s.lay(
        tile,
        Mat::Asphalt,
        &[
            [-918.4, 1417.0],
            [-918.4, 1384.0],
            [-917.0, 1379.4],
            [-913.0, 1375.0],
            [-907.0, 1372.6],
            [-904.8, 1361.4],
            [-898.6, 1361.4],
            [-898.4, 1370.0],
            [-895.0, 1372.0],
            [-884.6, 1371.8],
            [-881.0, 1368.0],
            [-875.0, 1368.0],
            [-875.0, 1417.0],
        ],
        1,
    );
    s.lay_path(tile, concrete, COVERED, 2.4, 2);
    s.lay_path(tile, concrete, COVERED_SOUTH, 2.4, 2);
    let line = |s: &mut Scene, r: [f32; 4]| s.lay(tile, Mat::WhitePaint, &rect(r), 3);
    for z in [1389.2, 1391.9, 1394.7, 1397.4, 1400.2, 1403.0, 1405.8, 1408.6] {
        line(s, [-912.2, z - 0.05, -901.2, z + 0.05]);
    }
    line(s, [-906.75, 1381.0, -906.65, 1408.6]);
    for i in 0..11 {
        let z = 1381.0 + i as f32 * 2.78;
        line(s, [-894.8, z - 0.05, -889.2, z + 0.05]);
        line(s, [-880.0, z - 0.05, -875.6, z + 0.05]);
    }
    s.lay(tile, Mat::BlueCloth, &rect([-903.4, 1381.6, -902.0, 1382.8]), 3);
}

pub fn draw(s: &mut Scene) {
    for p in posts() {
        s.mat(Mat::PaintGrey)
            .block(up(p, 1.35), Vec3::X, Vec3::new(0.12, 2.7, 0.12));
    }
    for (p, tall) in sail_posts() {
        s.mat(Mat::Steel)
            .block(up(p, tall / 2.0), Vec3::X, Vec3::new(0.11, tall, 0.11));
    }
    // Each sail sags between its four corners.
    let corners: Vec<(Vec2, f32)> = sail_posts().collect();
    for (n, (at, ..)) in SAILS.into_iter().enumerate() {
        let at4: Vec<Vec3> = corners[n * 4..n * 4 + 4].iter().map(|&(p, tall)| up(p, tall)).collect();
        let middle = at4.iter().sum::<Vec3>() / 4.0 - Vec3::Y * 0.15;
        for i in 0..4 {
            let (a, b) = (at4[i], at4[(i + 1) % 4]);
            let pulled = (a + b) / 2.0 + (middle - (a + b) / 2.0) * 0.14;
            for (p, q) in [(a, pulled), (pulled, b)] {
                sheet3(s, C(0xd9d6ae), &[p, q, middle], up(at, 60.0));
                sheet3(
                    s,
                    C(0xb9b691),
                    &[p - Vec3::Y * 0.01, q - Vec3::Y * 0.01, middle - Vec3::Y * 0.01],
                    up(at, -60.0),
                );
            }
        }
    }
    for (a, b) in SWINGS {
        let level = (b - a).normalize();
        let along = Vec3::new(level.x, 0.0, level.y);
        let (from, to) = (up(a, 2.4), up(b, 2.4));
        s.mat(Mat::Steel)
            .block((from + to) / 2.0, along, Vec3::new(from.distance(to), 0.08, 0.08));
        for p in [a, b] {
            s.mat(Mat::Steel).block(up(p, 1.2), along, Vec3::new(0.08, 2.4, 0.08));
        }
        let count = (a.distance(b) / 1.5) as usize;
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            for side in [-0.24, 0.24] {
                s.mat(Mat::Metal)
                    .block(up(p + level * side, 1.42), along, Vec3::new(0.015, 1.9, 0.015));
            }
            s.mat(Mat::Navy).block(up(p, 0.47), along, Vec3::new(0.5, 0.04, 0.18));
        }
    }
    climbing(s);
    for line in FENCES {
        fence(s, line, 1.3, (0.3, 0.012), Mat::Metal);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Metal);
    }
    for p in URNS {
        let y = map::ground(p);
        lathe(
            s,
            C(0x6d675d),
            [p.x, p.y],
            &[
                (y, 0.2),
                (y + 0.1, 0.2),
                (y + 0.16, 0.09),
                (y + 0.3, 0.1),
                (y + 0.45, 0.24),
                (y + 0.7, 0.21),
                (y + 0.76, 0.27),
            ],
            12,
            0.0,
        );
        for i in 0..7 {
            let way = Vec2::from_angle(i as f32 * 0.9) * 0.17;
            s.mat(Mat::FreshLeaf)
                .tuft(up(p + way, 0.86), Vec3::new(0.18, 0.15, 0.18));
        }
    }
    lantern(s, LAMP);
    for (plan, tall) in MACHINES {
        let y = map::ground(Vec2::new(plan[0], plan[1]));
        cube(
            s,
            C(0xb5b3a8),
            [plan[0], plan[2]],
            [y - 0.4, y + tall],
            [plan[1], plan[3]],
        );
        let count = ((plan[2] - plan[0]) / 1.2) as usize;
        for i in 0..count {
            let x = plan[0] + 0.6 + i as f32 * 1.2;
            lathe(
                s,
                IRON,
                [x, (plan[1] + plan[3]) / 2.0],
                &[(y + tall, 0.4), (y + tall + 0.05, 0.4)],
                10,
                0.0,
            );
        }
    }
    for (x, z, size) in [
        (-975.6, 1319.4, 1.2),
        (-976.4, 1328.6, 1.1),
        (-975.2, 1378.4, 1.2),
        (-975.6, 1388.2, 1.1),
        (-973.6, 1337.0, 1.3),
        (-973.0, 1371.6, 1.2),
        (-923.0, 1373.0, 0.8),
        (-923.0, 1375.6, 0.8),
        (-923.2, 1378.0, 0.8),
        (-916.0, 1370.4, 0.9),
    ] {
        shrub(s, Vec2::new(x, z), size, Mat::DarkLeaf);
    }
}

/// The two climbing frames: decks on posts, yellow slides and a red one.
fn climbing(s: &mut Scene) {
    for (x0, z0, x1, z1, roof) in [
        (-893.4, 1352.4, -891.6, 1354.2, 0x2f3360),
        (-890.0, 1352.4, -888.2, 1354.2, 0x2f3360),
        (-889.2, 1356.6, -887.4, 1358.4, 0x2f3360),
        (-889.4, 1314.6, -887.7, 1316.4, 0xc99a2a),
    ] {
        let y = map::ground(Vec2::new(x0, z0));
        for (x, z) in [(x0, z0), (x1, z0), (x1, z1), (x0, z1)] {
            cube(
                s,
                C(0x34386a),
                [x - 0.05, x + 0.05],
                [y - 0.2, y + 2.9],
                [z - 0.05, z + 0.05],
            );
        }
        cube(s, C(0x34386a), [x0, x1], [y + 1.25, y + 1.33], [z0, z1]);
        let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        ink(s, C(roof), |b| b.cone(Vec3::new(xm, y + 2.85, zm), 1.35, 0.8));
    }
    for (a, b, rgb) in [
        (vec2(-893.4, 1353.4), vec2(-895.4, 1353.8), 0xd9b02c),
        (vec2(-887.4, 1357.4), vec2(-885.8, 1359.8), 0xd9b02c),
        (vec2(-888.6, 1314.6), vec2(-888.7, 1312.6), 0xd9b02c),
        (vec2(-887.7, 1315.6), vec2(-886.2, 1316.8), 0xc23a2a),
    ] {
        let (from, to) = (up(a, 1.3), up(b, 0.2));
        let along = (to - from).normalize();
        let side = along.cross(Vec3::Y).normalize();
        ink(s, C(rgb), |batch| {
            batch.tilted_block(
                (from + to) / 2.0,
                along,
                side.cross(along),
                Vec3::new(from.distance(to), 0.06, 0.55),
            );
            for edge in [-0.27, 0.27] {
                batch.tilted_block(
                    (from + to) / 2.0 + side * edge + Vec3::Y * 0.1,
                    along,
                    side.cross(along),
                    Vec3::new(from.distance(to), 0.2, 0.04),
                );
            }
        });
    }
}
