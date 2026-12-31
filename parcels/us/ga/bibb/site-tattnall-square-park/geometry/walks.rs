//! The walks, the car park, and the lamps, benches and bins along them.

use super::{
    outdoors::{bench, lantern},
    plaza::CENTRE,
    *,
};

/// From the arch at the corner of College Street to the first round place, and on to where the brick ends.
pub const DIAGONAL: &[Vec2] = &[
    vec2(-1024.5, 1285.4),
    vec2(-1038.5, 1302.0),
    vec2(-1051.0, 1320.0),
];
/// Round the pickleball house.
const CURVE: &[Vec2] = &[
    vec2(-1051.0, 1320.0),
    vec2(-1057.0, 1325.0),
    vec2(-1070.0, 1328.0),
    vec2(-1080.0, 1332.0),
    vec2(-1086.0, 1337.0),
    vec2(-1091.0, 1345.0),
    vec2(-1092.5, 1353.0),
    vec2(-1091.0, 1361.0),
    vec2(-1090.0, 1368.0),
    vec2(-1094.0, 1374.0),
];
const TO_FOUNTAIN: &[Vec2] = &[
    vec2(-1094.0, 1374.0),
    vec2(-1105.5, 1388.0),
    vec2(-1119.6, 1405.6),
];
const TO_HOUSE: &[Vec2] = &[vec2(-1067.5, 1328.4), vec2(-1067.5, 1342.4)];
const NORTH: &[Vec2] = &[vec2(-1129.2, 1342.0), vec2(-1129.2, 1403.0)];
const WEST: &[Vec2] = &[vec2(-1251.0, 1418.4), vec2(-1144.0, 1418.0)];
const EAST: &[Vec2] = &[vec2(-1114.8, 1416.9), vec2(-1010.5, 1416.4)];
pub const NORTH_WEST: &[Vec2] = &[
    vec2(-1250.0, 1268.0),
    vec2(-1240.0, 1282.0),
    vec2(-1229.0, 1296.0),
    vec2(-1220.0, 1303.0),
    vec2(-1208.0, 1312.0),
    vec2(-1196.0, 1318.0),
    vec2(-1187.0, 1325.0),
    vec2(-1180.0, 1331.0),
    vec2(-1175.0, 1338.0),
    vec2(-1173.0, 1346.0),
    vec2(-1171.0, 1353.0),
    vec2(-1166.0, 1364.0),
    vec2(-1159.0, 1377.0),
    vec2(-1152.0, 1388.0),
    vec2(-1147.0, 1400.0),
    vec2(-1141.6, 1407.6),
];
const SOUTH_WEST: &[Vec2] = &[
    vec2(-1138.4, 1428.6),
    vec2(-1150.8, 1437.2),
    vec2(-1156.0, 1445.0),
    vec2(-1169.4, 1465.3),
    vec2(-1181.6, 1478.3),
    vec2(-1199.1, 1500.0),
    vec2(-1212.0, 1515.0),
    vec2(-1240.0, 1553.0),
    vec2(-1249.0, 1564.0),
];
const SOUTH_EAST: &[Vec2] = &[
    vec2(-1121.0, 1429.4),
    vec2(-1110.0, 1444.0),
    vec2(-1100.0, 1457.4),
    vec2(-1090.0, 1471.0),
    vec2(-1080.0, 1484.4),
    vec2(-1070.3, 1500.0),
    vec2(-1050.0, 1527.0),
    vec2(-1028.7, 1555.4),
];
const COURT_SPUR: &[Vec2] = &[vec2(-1064.8, 1458.4), vec2(-1064.8, 1469.8)];
const PLAY: &[Vec2] = &[
    vec2(-1088.0, 1474.0),
    vec2(-1078.0, 1467.4),
    vec2(-1071.0, 1466.0),
    vec2(-1066.0, 1469.0),
    vec2(-1060.0, 1473.0),
    vec2(-1052.0, 1469.6),
    vec2(-1046.0, 1468.4),
    vec2(-1036.0, 1470.0),
    vec2(-1028.0, 1466.0),
    vec2(-1022.0, 1465.5),
    vec2(-1010.5, 1465.5),
];
const ROUND_PLAY: &[Vec2] = &[
    vec2(-1060.0, 1473.0),
    vec2(-1056.6, 1482.0),
    vec2(-1054.4, 1492.0),
    vec2(-1053.6, 1500.0),
    vec2(-1050.0, 1505.0),
    vec2(-1044.0, 1506.0),
    vec2(-1038.0, 1503.0),
    vec2(-1036.4, 1494.0),
    vec2(-1036.4, 1488.0),
];
const TO_RESTROOMS: &[Vec2] = &[
    vec2(-1096.0, 1463.0),
    vec2(-1088.0, 1462.6),
    vec2(-1080.0, 1468.4),
];
const FROM_CAR_PARK: &[Vec2] = &[
    vec2(-1107.8, 1325.6),
    vec2(-1100.0, 1326.8),
    vec2(-1092.0, 1330.0),
    vec2(-1085.0, 1335.8),
];
const TO_COLLEGE: &[Vec2] = &[
    vec2(-1054.0, 1322.6),
    vec2(-1048.0, 1330.0),
    vec2(-1038.0, 1332.0),
    vec2(-1020.0, 1330.0),
    vec2(-1010.5, 1330.0),
];
/// Between the courts, with a way in to the south ones at each end of the row.
const COURTS: &[Vec2] = &[vec2(-1055.1, 1358.6), vec2(-1055.1, 1416.6)];
const HOUSE_WALK: &[Vec2] = &[vec2(-1076.0, 1360.4), vec2(-1055.1, 1360.4)];
const SOUTH_GATES: [&[Vec2]; 2] = [
    &[vec2(-1065.8, 1416.6), vec2(-1065.8, 1422.0)],
    &[vec2(-1037.1, 1416.6), vec2(-1037.1, 1422.0)],
];
const AROUND: &[&[Vec2]] = &[
    &[
        vec2(-1010.7, 1289.0),
        vec2(-1010.7, 1534.0),
        vec2(-1014.0, 1539.0),
        vec2(-1028.7, 1555.4),
        vec2(-1029.0, 1565.0),
        vec2(-1249.0, 1564.6),
        vec2(-1252.6, 1558.0),
        vec2(-1252.6, 1278.0),
        vec2(-1250.0, 1268.5),
        vec2(-1160.0, 1269.2),
    ],
    &[vec2(-1107.0, 1268.5), vec2(-1030.0, 1268.5)],
];

/// Every walk, with how wide it is.
pub fn all() -> Vec<(&'static str, &'static [Vec2], f32)> {
    let mut all = vec![
        ("walk from the arch", DIAGONAL, 3.0),
        ("curve by the house", CURVE, 3.0),
        ("way to the fountain", TO_FOUNTAIN, 3.0),
        ("way to the house", TO_HOUSE, 2.4),
        ("north walk", NORTH, 2.4),
        ("west walk", WEST, 2.4),
        ("east walk", EAST, 2.6),
        ("north-west walk", NORTH_WEST, 2.2),
        ("south-west walk", SOUTH_WEST, 2.0),
        ("south-east walk", SOUTH_EAST, 2.2),
        ("way to the playground", PLAY, 2.0),
        ("spur by the drinking fountain", COURT_SPUR, 1.86),
        ("walk round the playground", ROUND_PLAY, 2.0),
        ("way to the restrooms", TO_RESTROOMS, 2.0),
        ("way from the car park", FROM_CAR_PARK, 2.4),
        ("way to College Street", TO_COLLEGE, 2.0),
        ("walk between the courts", COURTS, 3.4),
        ("walk by the house", HOUSE_WALK, 3.0),
    ];
    all.extend(SOUTH_GATES.iter().map(|&line| ("gate walk", line, 2.0)));
    all.extend(AROUND.iter().map(|&line| ("sidewalk", line, 2.4)));
    all
}

/// The round places on the diagonal, and how wide they are.
pub const CIRCLES: [(Vec2, f32); 2] = [(vec2(-1038.5, 1302.0), 3.7), (vec2(-1105.5, 1388.0), 3.5)];

const CAR_PARK: &[[f32; 2]] = &[
    [-1149.8, 1270.0],
    [-1138.0, 1270.0],
    [-1138.0, 1262.0],
    [-1131.0, 1262.0],
    [-1131.0, 1270.0],
    [-1123.0, 1270.0],
    [-1123.0, 1262.0],
    [-1115.0, 1262.0],
    [-1115.0, 1270.0],
    [-1107.6, 1270.0],
    [-1107.6, 1328.6],
    [-1112.9, 1328.6],
    [-1115.1, 1335.9],
    [-1122.0, 1340.8],
    [-1129.5, 1341.9],
    [-1137.3, 1340.7],
    [-1142.0, 1337.6],
    [-1145.4, 1328.7],
    [-1149.8, 1328.7],
];
/// Cars that are parked there: the bays from the north, in the rows from the west.
const PARKED: [(usize, usize); 13] = [
    (0, 1),
    (0, 4),
    (0, 5),
    (0, 11),
    (1, 2),
    (1, 9),
    (1, 14),
    (2, 3),
    (2, 8),
    (3, 0),
    (3, 6),
    (3, 7),
    (3, 15),
];
/// The middles of the four rows of bays.
const ROWS: [f32; 4] = [-1147.0, -1131.6, -1126.2, -1110.4];

fn bay(row: usize, i: usize) -> Vec2 {
    vec2(ROWS[row], 1277.4 + i as f32 * 2.9)
}

/// Where the lamps stand: beside the walks, one every so often.
pub fn lamps() -> Vec<Vec2> {
    let mut found: Vec<Vec2> = Vec::new();
    for (line, first) in [
        (DIAGONAL, 9.0),
        (CURVE, 14.0),
        (TO_FOUNTAIN, 8.0),
        (NORTH, 14.0),
        (WEST, 16.0),
        (EAST, 24.0),
        (NORTH_WEST, 18.0),
        (SOUTH_WEST, 20.0),
        (SOUTH_EAST, 22.0),
    ] {
        let mut left = first;
        for w in line.windows(2) {
            let (along, length) = ((w[1] - w[0]).normalize(), w[0].distance(w[1]));
            while left < length {
                let p = w[0] + along * left + along.perp() * 2.3;
                let clear = all()
                    .iter()
                    .all(|(_, line, wide)| from_line(p, line) > wide / 2.0 + 0.4);
                if clear
                    && p.distance(CENTRE) > 17.0
                    && CIRCLES.iter().all(|c| c.0.distance(p) > c.1 + 1.2)
                    && TREES
                        .iter()
                        .all(|t| Vec2::new(t[0], t[1]).distance(p) > 1.4)
                    && !courts::inside(p, 1.0)
                {
                    found.push(p);
                }
                left += 28.0;
            }
            left -= length;
        }
    }
    found
}

/// Benches: where, and the way they face.
const BENCHES: [(Vec2, Vec2); 12] = [
    (vec2(-1131.6, 1362.0), vec2(1.0, 0.0)),
    (vec2(-1126.8, 1384.0), vec2(-1.0, 0.0)),
    (vec2(-1180.0, 1415.6), vec2(0.0, 1.0)),
    (vec2(-1214.0, 1420.8), vec2(0.0, -1.0)),
    (vec2(-1090.0, 1419.4), vec2(0.0, -1.0)),
    (vec2(-1105.8, 1446.0), vec2(-0.8, 0.6)),
    (vec2(-1163.4, 1364.6), vec2(-0.9, 0.4)),
    (vec2(-1057.8, 1486.0), vec2(1.0, -0.2)),
    (vec2(-1034.0, 1477.4), vec2(-1.0, 0.0)),
    (vec2(-1046.0, 1508.2), vec2(0.0, -1.0)),
    (vec2(-1082.6, 1330.2), vec2(-0.5, 0.86)),
    (vec2(-1193.0, 1496.4), vec2(-0.78, 0.62)),
];
const BINS: [Vec2; 7] = [
    vec2(-1126.9, 1346.0),
    vec2(-1080.0, 1362.6),
    vec2(-1097.6, 1465.0),
    vec2(-1063.6, 1475.4),
    vec2(-1057.8, 1419.0),
    vec2(-1144.6, 1420.8),
    vec2(-1030.6, 1287.6),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (_, line, wide) in all() {
        s.lay_path(tile, Mat::Concrete, line, wide, 1);
    }
    // Panels of brick between the concrete edges of the great walk, and bands across the rest of it.
    for line in [DIAGONAL, TO_FOUNTAIN] {
        for (a, b) in outdoors::pieces(line, 3.4) {
            let gap = (b - a).normalize() * 0.22;
            s.lay(tile, Mat::RedPaver, &Model::band(a + gap, b - gap, 2.1), 2);
        }
    }
    for (a, b) in outdoors::pieces(CURVE, 4.5) {
        let along = (b - a).normalize();
        s.lay(
            tile,
            Mat::RedPaver,
            &Model::band(a - along * 0.2, a + along * 0.2, 3.0),
            2,
        );
    }
    for (at, wide) in CIRCLES {
        s.lay(tile, Mat::Concrete, &round(at, wide, 24), 3);
        s.lay(tile, Mat::RedPaver, &round(at, wide - 0.5, 24), 4);
    }
    // The half round place at College Street.
    s.lay(
        tile,
        Mat::RedPaver,
        &round(vec2(-1013.0, 1416.8), 4.2, 20),
        2,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &round(vec2(-1013.0, 1416.8), 3.6, 20),
        3,
    );
    s.lay(tile, Mat::Asphalt, CAR_PARK, 1);
    for row in 0..4 {
        for i in 0..=17 {
            let p = bay(row, i) - Vec2::Y * 1.45;
            s.lay(
                tile,
                Mat::WhitePaint,
                &rect([p.x - 2.5, p.y - 0.05, p.x + 2.5, p.y + 0.05]),
                2,
            );
        }
    }
    s.lay(
        tile,
        Mat::Lawn,
        &rect([-1130.4, 1331.0, -1127.4, 1333.6]),
        2,
    );
}

pub fn draw(s: &mut Scene) {
    for p in lamps() {
        lantern(s, p);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Charcoal);
    }
    for p in BINS {
        s.mat(Mat::Ivy)
            .block(up(p, 0.45), Vec3::X, Vec3::new(0.5, 0.95, 0.5));
        s.mat(Mat::Metal)
            .block(up(p, 0.96), Vec3::X, Vec3::new(0.56, 0.08, 0.56));
    }
    for (row, i) in PARKED {
        s.car(bay(row, i).into(), if row % 2 == 0 { 90.0 } else { 270.0 });
    }
    // Low curved walls to sit on, round the first circle.
    for (a, b) in circle_walls() {
        let along = (b - a).normalize();
        let level = Vec3::new(along.x, 0.0, along.y);
        s.mat(Mat::RedBrick).block(
            up((a + b) / 2.0, 0.18),
            level,
            Vec3::new(a.distance(b) + 0.06, 0.44, 0.4),
        );
        s.mat(Mat::Stone).block(
            up((a + b) / 2.0, 0.43),
            level,
            Vec3::new(a.distance(b) + 0.08, 0.08, 0.48),
        );
    }
}

/// The two seat walls of the circle nearest to the arch.
pub fn circle_walls() -> Vec<(Vec2, Vec2)> {
    let (at, wide) = CIRCLES[0];
    let way = (DIAGONAL[2] - DIAGONAL[0]).normalize().perp();
    let point = |side: f32, i: i32| {
        at + Vec2::from_angle(i as f32 * 0.24).rotate(way * side) * (wide - 0.1)
    };
    [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| (-3..3).map(move |i| (side, i)))
        .map(|(side, i)| (point(side, i), point(side, i + 1)))
        .collect()
}
