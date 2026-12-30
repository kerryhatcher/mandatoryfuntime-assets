//! The fences, the creek, the shelter, the obstacles, the worn paths and the car park.

use super::{
    outdoors::{fence, shrub},
    *,
};

pub const CREEK: [Vec2; 25] = [
    vec2(-1355.6, 1073.9),
    vec2(-1350.0, 1070.0),
    vec2(-1344.0, 1060.0),
    vec2(-1335.0, 1047.0),
    vec2(-1328.0, 1037.0),
    vec2(-1320.0, 1030.0),
    vec2(-1312.0, 1022.4),
    vec2(-1308.5, 1020.0),
    vec2(-1305.6, 1016.0),
    vec2(-1303.4, 1010.0),
    vec2(-1301.0, 1003.0),
    vec2(-1295.4, 996.0),
    vec2(-1291.0, 991.4),
    vec2(-1288.0, 987.0),
    vec2(-1287.0, 981.0),
    vec2(-1283.6, 976.0),
    vec2(-1280.6, 971.6),
    vec2(-1277.0, 966.6),
    vec2(-1273.4, 963.0),
    vec2(-1270.2, 961.8),
    vec2(-1267.4, 959.0),
    vec2(-1265.4, 956.0),
    vec2(-1265.2, 953.5),
    vec2(-1266.4, 951.2),
    vec2(-1268.0, 949.9),
];
const GULLY: [Vec2; 3] = [vec2(-1297.0, 999.0), vec2(-1291.0, 1001.0), vec2(-1286.0, 1003.0)];

/// The gates, which stand open: from the car park to each side through a pen, and between the two small lawns.
pub const GATES: [Vec2; 5] = [
    vec2(-1302.5, 1081.4),
    vec2(-1302.5, 1079.0),
    vec2(-1299.8, 1084.9),
    vec2(-1297.4, 1084.9),
    vec2(-1293.0, 1061.57),
];
const GATE_HALF: f32 = 0.7;
const HIGH: f32 = 1.5;
const FENCES: [&[Vec2]; 5] = [
    &[
        vec2(-1299.8, 1081.3),
        vec2(-1345.6, 1083.3),
        vec2(-1345.6, 1085.2),
        vec2(-1354.7, 1085.2),
        vec2(-1357.0, 1083.0),
        vec2(-1357.0, 968.0),
        vec2(-1330.0, 963.0),
        vec2(-1300.0, 964.0),
        vec2(-1279.0, 968.0),
        vec2(-1271.0, 972.0),
        vec2(-1266.0, 988.0),
        vec2(-1262.0, 1006.0),
        vec2(-1248.0, 1005.0),
        vec2(-1235.0, 1014.0),
        vec2(-1273.0, 1022.0),
        vec2(-1273.0, 1035.0),
    ],
    &[
        vec2(-1273.0, 1035.0),
        vec2(-1273.0, 1093.7),
        vec2(-1299.8, 1093.7),
        vec2(-1299.8, 1050.0),
        vec2(-1296.0, 1050.0),
        vec2(-1285.6, 1049.0),
        vec2(-1285.6, 1036.0),
        vec2(-1273.0, 1035.0),
    ],
    &[vec2(-1299.8, 1062.0), vec2(-1273.0, 1060.3)],
    &[
        vec2(-1304.4, 1081.5),
        vec2(-1304.4, 1079.0),
        vec2(-1300.8, 1079.0),
        vec2(-1300.8, 1081.34),
    ],
    &[
        vec2(-1299.8, 1083.1),
        vec2(-1297.4, 1083.1),
        vec2(-1297.4, 1086.7),
        vec2(-1299.8, 1086.7),
    ],
];

pub const SHELTER: Vec2 = vec2(-1290.4, 1045.5);
const RING: Vec2 = vec2(-1313.0, 1051.2);
const BENCHES: [(Vec2, Vec2); 6] = [
    (vec2(-1280.7, 1075.0), vec2(-1.0, 0.0)),
    (vec2(-1339.0, 1023.8), vec2(1.0, 0.0)),
    (vec2(-1290.4, 1043.9), vec2(0.0, 1.0)),
    (vec2(-1307.6, 1064.0), vec2(1.0, 0.0)),
    (vec2(-1330.0, 1073.0), vec2(0.0, -1.0)),
    (vec2(-1282.0, 1053.4), vec2(-1.0, 0.0)),
];
const WATER_POST: Vec2 = vec2(-1308.9, 1076.5);
const LIBRARY: Vec2 = vec2(-1306.4, 1083.0);
const SIGN: Vec2 = vec2(-1308.8, 1083.4);

/// The worn earth, from the gate to the shelter and the small bridge, and along the banks.
pub const TRACKS: [(&[Vec2], f32); 4] = [
    (
        &[
            vec2(-1302.5, 1083.4),
            vec2(-1302.5, 1078.0),
            vec2(-1304.4, 1070.0),
            vec2(-1304.0, 1058.0),
            vec2(-1302.0, 1048.0),
            vec2(-1304.0, 1040.0),
            vec2(-1310.0, 1036.0),
            vec2(-1314.8, 1033.3),
        ],
        2.2,
    ),
    (&[vec2(-1302.0, 1048.0), vec2(-1290.4, 1046.0)], 2.0),
    (
        &[
            vec2(-1323.7, 1026.2),
            vec2(-1326.0, 1016.0),
            vec2(-1320.0, 1002.0),
            vec2(-1306.0, 989.0),
            vec2(-1295.6, 987.0),
        ],
        1.6,
    ),
    (
        &[
            vec2(-1300.6, 1084.9),
            vec2(-1296.0, 1084.9),
            vec2(-1290.0, 1078.0),
            vec2(-1292.0, 1066.0),
            vec2(-1293.0, 1061.6),
            vec2(-1292.0, 1056.6),
        ],
        1.6,
    ),
];
const LOT: [f32; 4] = [-1351.0, 1085.6, -1300.2, 1101.0];
const CARS: [(Vec2, f32); 5] = [
    (vec2(-1345.0, 1097.6), 0.0),
    (vec2(-1336.0, 1097.8), 180.0),
    (vec2(-1333.0, 1097.4), 0.0),
    (vec2(-1318.0, 1097.6), 0.0),
    (vec2(-1312.0, 1097.8), 180.0),
];

fn shelter_posts() -> [Vec2; 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| SHELTER + vec2(x, z) * 2.0)
}

fn runs() -> Vec<[Vec2; 2]> {
    FENCES
        .iter()
        .flat_map(|line| outdoors::with_gates(line, &GATES, GATE_HALF))
        .collect()
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(LOT), 1);
    for i in 0..17 {
        let x = -1349.0 + i as f32 * 2.9;
        s.lay(tile, Mat::WhitePaint, &rect([x - 0.05, 1095.4, x + 0.05, 1100.4]), 2);
    }
    for (line, wide) in TRACKS {
        s.lay_path(tile, Mat::Dirt, line, wide, 1);
    }
    s.lay_path(tile, Mat::Cobble, &CREEK[..4], 6.0, 2);
    s.lay_path(tile, Mat::Dirt, &CREEK[3..], 3.6, 2);
    s.lay_path(tile, Mat::Dirt, &GULLY, 1.4, 1);
    s.lay_path(tile, Mat::Water, &CREEK, 1.9, 3);
    s.lay(tile, Mat::Charcoal, &round(RING, 6.6, 8), 1);
    s.lay(tile, Mat::Mulch, &round(RING, 6.4, 8), 2);
    s.lay(
        tile,
        Mat::Concrete,
        &rect([SHELTER.x - 2.4, SHELTER.y - 2.4, SHELTER.x + 2.4, SHELTER.y + 2.4]),
        2,
    );
    s.lay(tile, Mat::Concrete, &rect([-1310.0, 1075.6, -1306.4, 1078.6]), 2);
    s.lay(tile, Mat::Concrete, &rect([-1304.4, 1079.0, -1300.8, 1085.6]), 2);
    s.lay(tile, Mat::Concrete, &rect([-1300.8, 1083.1, -1297.4, 1086.7]), 3);
}

pub fn draw(s: &mut Scene) {
    for line in runs() {
        fence(s, &line, HIGH, (0.14, 0.018), Mat::Metal);
    }
    // The gate leaves, folded back against the fence beside each gap.
    for gate in GATES {
        let Some(w) = FENCES
            .iter()
            .flat_map(|line| line.windows(2))
            .find(|w| map::distance_to_line(gate, w[0], w[1]) < 0.2)
        else {
            continue;
        };
        let along = (w[1] - w[0]).normalize();
        let out = along.perp() * 0.09;
        let (a, b) = (
            gate + along * GATE_HALF + out,
            gate + along * (GATE_HALF * 2.0 - 0.1) + out,
        );
        for y in [0.25, 1.35] {
            s.mat(Mat::Steel).block(
                (up(a, y) + up(b, y)) / 2.0,
                Vec3::new(along.x, 0.0, along.y),
                Vec3::new(a.distance(b), 0.05, 0.03),
            );
        }
    }
    // Riprap on both banks at the lower end.
    for (a, b) in outdoors::pieces(&CREEK[..4], 0.8) {
        let aside = (b - a).normalize().perp();
        for off in [-3.4, -2.5, -1.7, 1.7, 2.5, 3.4] {
            let p = a + aside * (off + 0.4 * (s.random() - 0.5));
            if contains(EDGE, p) {
                boulder(s, p, 0.05, 0.35);
            }
        }
    }
    for (i, (a, b)) in outdoors::pieces(&CREEK[3..], 2.3).into_iter().enumerate() {
        let side = if i % 2 == 0 { 1.5 } else { -1.6 };
        let p = a + (b - a).normalize().perp() * side;
        if bridges::BRIDGES.iter().all(|bridge| from_line(p, bridge) > 1.6) {
            boulder(s, p, 0.04, 0.22);
            shrub(s, p + (b - a) * 0.4, 0.28, Mat::FreshLeaf);
        }
    }
    shelter(s);
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Charcoal);
    }
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    agility(s);
    furniture(s);
}

fn shelter(s: &mut Scene) {
    let y = map::ground(SHELTER);
    let red = C(0x9c3a2e);
    for p in shelter_posts() {
        cube(
            s,
            red,
            [p.x - 0.1, p.x + 0.1],
            [y - 0.3, y + 2.4],
            [p.y - 0.1, p.y + 0.1],
        );
    }
    let (x, z) = (SHELTER.x, SHELTER.y);
    for side in [-2.0, 2.0] {
        cube(
            s,
            red,
            [x - 2.1, x + 2.1],
            [y + 2.2, y + 2.42],
            [z + side - 0.08, z + side + 0.08],
        );
        cube(
            s,
            red,
            [x + side - 0.08, x + side + 0.08],
            [y + 2.2, y + 2.42],
            [z - 1.9, z + 1.9],
        );
    }
    s.hip(
        Mat::BrownShingle,
        [x - 2.5, z - 2.5, x + 2.5, z + 2.5],
        y + 2.42,
        y + 3.4,
    );
    // Its ceiling, seen from below.
    let up3 = |dx: f32, dz: f32| Vec3::new(x + dx, y + 2.41, z + dz);
    sheet3(
        s,
        M(Mat::Pine),
        &[up3(-2.5, -2.5), up3(2.5, -2.5), up3(2.5, 2.5), up3(-2.5, 2.5)],
        up3(0.0, 0.0) - Vec3::Y * 9.0,
    );
}

fn agility(s: &mut Scene) {
    let y = map::ground(vec2(-1289.0, 1056.0));
    // A tunnel: rings of blue tube.
    for i in 0..8 {
        let x = -1289.5 + i as f32 * 0.4;
        let f = Face::new(Vec3::new(x, y + 0.42, 1059.5), Vec3::X);
        ring(
            s,
            C(if i % 2 == 0 { 0x2f5f9e } else { 0x39699f }),
            f,
            [0.0, 0.0],
            0.4,
            0.5,
            [0.0, 0.4],
        );
    }
    // The frame: two sloping boards that meet.
    for (from, to) in [
        (vec2(-1297.0, 1058.6), vec2(-1295.7, 1058.6)),
        (vec2(-1294.4, 1058.6), vec2(-1295.7, 1058.6)),
    ] {
        let (a, b) = (up(from, 0.03), up(to, 1.05));
        let way = (b - a).normalize();
        s.tinted(0x9c3a2e, |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                (Vec3::Y - way * way.y).normalize(),
                Vec3::new(a.distance(b), 0.06, 1.0),
            )
        });
    }
    for x in [-1290.7, -1289.0, -1287.3] {
        let f = Face::new(Vec3::new(x, y + 0.85, 1055.0), Vec3::X);
        ring(s, C(0xe2b92e), f, [0.0, 0.0], 0.4, 0.46, [-0.03, 0.03]);
        for z in [1054.5, 1055.5] {
            cube(
                s,
                M(Mat::Trim),
                [x - 0.035, x + 0.035],
                [y - 0.1, y + 1.35],
                [z - 0.035, z + 0.035],
            );
        }
        cube(
            s,
            M(Mat::Trim),
            [x - 0.03, x + 0.03],
            [y + 1.31, y + 1.36],
            [1054.5, 1055.5],
        );
    }
    for x in [-1289.8, -1288.4] {
        cube(
            s,
            C(0x9c3a2e),
            [x - 0.03, x + 0.03],
            [y - 0.1, y + 0.5],
            [1050.7, 1051.9],
        );
    }
    let p = vec2(-1282.5, 1057.0);
    cube(
        s,
        C(0x2f5f9e),
        [p.x - 0.06, p.x + 0.06],
        [map::ground(p) - 0.1, map::ground(p) + 1.1],
        [p.y - 0.06, p.y + 0.06],
    );
}

fn furniture(s: &mut Scene) {
    let p = WATER_POST;
    let y = map::ground(p);
    cube(
        s,
        M(Mat::Ivy),
        [p.x - 0.09, p.x + 0.09],
        [y - 0.1, y + 1.0],
        [p.y - 0.09, p.y + 0.09],
    );
    cube(
        s,
        M(Mat::Steel),
        [p.x + 0.09, p.x + 0.2],
        [y + 0.74, y + 0.8],
        [p.y - 0.02, p.y + 0.02],
    );
    // A small lending library, as a blue police box.
    let p = LIBRARY;
    let y = map::ground(p);
    let blue = C(0x1f3f77);
    cube(
        s,
        blue,
        [p.x - 0.4, p.x + 0.4],
        [y - 0.1, y + 0.08],
        [p.y - 0.4, p.y + 0.4],
    );
    cube(
        s,
        blue,
        [p.x - 0.33, p.x + 0.33],
        [y + 0.08, y + 1.55],
        [p.y - 0.33, p.y + 0.33],
    );
    cube(
        s,
        blue,
        [p.x - 0.37, p.x + 0.37],
        [y + 1.55, y + 1.72],
        [p.y - 0.37, p.y + 0.37],
    );
    cube(
        s,
        blue,
        [p.x - 0.28, p.x + 0.28],
        [y + 1.72, y + 1.8],
        [p.y - 0.28, p.y + 0.28],
    );
    cube(
        s,
        M(Mat::SignGlow),
        [p.x - 0.05, p.x + 0.05],
        [y + 1.8, y + 1.93],
        [p.y - 0.05, p.y + 0.05],
    );
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let f = Face::new(Vec3::new(p.x, y, p.y), out);
        for u in [-0.15, 0.15] {
            panel(s, M(Mat::Trim), f, [u - 0.1, u + 0.1], [1.15, 1.42], 0.335);
            for v in [0.2, 0.52, 0.84] {
                panel(s, C(0x18325f), f, [u - 0.1, u + 0.1], [v, v + 0.24], 0.335);
            }
        }
        s.letters(Mat::Trim, "FREE BOOKS", f.p(0.0, 1.66, 0.375), f.right, f.out, 0.0085);
    }
    // The sign beside the gate.
    let p = SIGN;
    let f = Face::new(up(p, 0.0), Vec3::Z);
    for u in [-0.68, 0.68] {
        slab(s, M(Mat::Metal), f, [u - 0.04, u + 0.04], [-0.1, 1.95], [-0.04, 0.04]);
    }
    slab(s, C(0x24523c), f, [-0.72, 0.72], [1.0, 1.9], [0.04, 0.08]);
    for (i, line) in ["MACON", "DOG PARK"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            line,
            f.p(0.0, 1.78 - i as f32 * 0.24, 0.085),
            f.right,
            f.out,
            0.024,
        );
    }
    s.letters(
        Mat::Trim,
        "PLEASE CLOSE THE GATES",
        f.p(0.0, 1.2, 0.085),
        f.right,
        f.out,
        0.0095,
    );
}
