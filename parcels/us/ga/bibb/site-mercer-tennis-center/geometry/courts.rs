//! The eight courts in their four pens, the stand of concrete beside the southern ones, the board and the car park.

use super::*;

/// Along a court to the south, and across it to the east.
const ALONG: Vec2 = Vec2::new(0.0262, 0.99966);
const ACROSS: Vec2 = Vec2::new(0.99966, -0.0262);
const COURTS: [[f32; 2]; 8] = [
    [-1047.4, 2102.0],
    [-1032.9, 2101.6],
    [-1046.4, 2139.0],
    [-1031.9, 2138.4],
    [-1044.8, 2194.6],
    [-1030.3, 2194.2],
    [-1043.8, 2231.7],
    [-1029.2, 2231.2],
];
/// The corners of the two groups of courts, from the north-west and round by the east, and the ends of the screen between their pens.
const PENS: [([[f32; 2]; 4], [[f32; 2]; 2]); 2] = [
    (
        [
            [-1057.3, 2084.0],
            [-1024.0, 2082.5],
            [-1022.2, 2156.7],
            [-1055.5, 2157.2],
        ],
        [[-1056.3, 2120.3], [-1023.6, 2119.3]],
    ),
    (
        [
            [-1054.5, 2176.2],
            [-1021.3, 2175.5],
            [-1019.5, 2249.0],
            [-1052.7, 2249.5],
        ],
        [[-1053.7, 2213.0], [-1020.3, 2212.2]],
    ),
];
const HIGH: f32 = 3.05;
/// How far from the screen between the pens the way into each starts and ends.
const GATE: [f32; 2] = [0.9, 2.3];

/// Eleven metres and a third of pole, with two or three lamps.
const POLES: [[f32; 2]; 16] = [
    [-1056.9, 2094.3],
    [-1056.35, 2111.9],
    [-1056.2, 2130.4],
    [-1055.8, 2148.5],
    [-1023.45, 2093.05],
    [-1022.85, 2111.75],
    [-1022.4, 2129.8],
    [-1022.05, 2147.85],
    [-1054.25, 2186.65],
    [-1053.85, 2205.4],
    [-1053.35, 2223.6],
    [-1052.9, 2241.7],
    [-1020.9, 2185.9],
    [-1020.4, 2204.35],
    [-1020.0, 2222.8],
    [-1019.7, 2240.9],
];

/// The stand: a floor of concrete a little over the courts.
const STAND: [[f32; 2]; 10] = [
    [-1018.3, 2189.2],
    [-1009.0, 2189.2],
    [-1009.0, 2201.4],
    [-1012.4, 2201.4],
    [-1012.4, 2207.4],
    [-1008.4, 2207.4],
    [-1008.4, 2217.0],
    [-1010.4, 2222.0],
    [-1008.0, 2235.5],
    [-1016.9, 2235.5],
];
/// Bleachers on it: the middle, how long, how many rows. People look west, to the courts.
const BLEACHERS: [([f32; 2], f32, usize); 4] = [
    ([-1014.2, 2194.2], 6.7, 5),
    ([-1014.3, 2201.8], 4.5, 2),
    ([-1013.8, 2223.1], 4.5, 2),
    ([-1013.0, 2230.4], 6.8, 5),
];

/// The board of the matches, behind the western fence.
const BOARD: ([f32; 2], [f32; 2], [f32; 2]) = ([-1055.6, 2191.0], [-1055.3, 2198.4], [32.9, 35.4]);

/// The fences: from and to, and whether a dark screen hangs on it. The eastern sides are open wire with a way into each pen.
fn fences() -> Vec<(Vec2, Vec2, bool)> {
    let mut all = Vec::new();
    for (pen, [west, east]) in PENS {
        let [nw, ne, se, sw, west, east] = [pen[0], pen[1], pen[2], pen[3], west, east].map(Vec2::from);
        all.extend([
            (nw, ne, true),
            (sw, se, true),
            (nw, west, true),
            (west, sw, true),
            (west, east, true),
        ]);
        for corner in [ne, se] {
            let out = (corner - east).normalize();
            all.push((east, east + out * GATE[0], false));
            all.push((east + out * GATE[1], corner, false));
        }
    }
    all
}

pub fn build(m: &mut Model) {
    for (a, b, screen) in fences() {
        for (a, b) in outdoors::pieces(&[a, b], 6.0) {
            let [low, high] = [map::ground(a).min(map::ground(b)), map::ground(a).max(map::ground(b))];
            m.edge(a, b, 0.08, low - 0.4, high + HIGH);
            if screen {
                m.show(Mat::Charcoal, Model::band(a, b, 0.03), low + 0.1, high + 2.75);
            }
        }
    }
    for [x, z] in POLES {
        let p = Vec2::new(x, z);
        m.solid(
            Mat::Steel,
            outdoors::round(p, 0.1, 8),
            map::ground(p) - 0.5,
            map::ground(p) + 3.0,
        );
    }
    for [x, z] in COURTS {
        let c = Vec2::new(x, z);
        // The net and its posts.
        let (a, b) = (c - ACROSS * 6.4, c + ACROSS * 6.4);
        let y = map::ground(c);
        m.edge(a, b, 0.08, y - 0.3, y + 1.0);
        m.show(Mat::Trim, Model::band(a, b, 0.06), y + 0.93, y + 1.0);
        for p in [a, b] {
            m.show(Mat::Charcoal, outdoors::round(p, 0.05, 8), y - 0.1, y + 1.07);
        }
    }
    for ([x, z], long, rows) in BLEACHERS {
        let c = Vec2::new(x, z);
        let foot = map::ground(c);
        for k in 0..rows {
            // Each row: a board to sit on, and one for the feet of those behind.
            let west = x - rows as f32 * 0.36 + k as f32 * 0.72;
            let seat = foot + 0.43 + 0.2 * k as f32;
            m.show(
                Mat::Metal,
                outdoors::rect([west, z - long / 2.0, west + 0.27, z + long / 2.0]),
                seat - 0.04,
                seat,
            );
            if k > 0 {
                m.show(
                    Mat::Metal,
                    outdoors::rect([west - 0.36, z - long / 2.0, west - 0.08, z + long / 2.0]),
                    seat - 0.44,
                    seat - 0.4,
                );
            }
        }
        let half = rows as f32 * 0.36;
        for (a, b) in [([x - half, z], [x + half, z])] {
            m.edge(a.into(), b.into(), long, foot - 0.3, foot + 0.45 + 0.2 * rows as f32);
        }
    }
    // Two cabinets for power and a transformer on their pads, south of the stand.
    for ([x, z], [wide, deep, high]) in [
        ([-1012.4, 2247.9], [3.0, 1.4, 1.7]),
        ([-1012.4, 2250.5], [3.0, 1.4, 1.7]),
        ([-1009.0, 2243.8], [1.6, 1.5, 1.4]),
    ] {
        let plan = |more: f32| {
            outdoors::rect([
                x - wide / 2.0 - more,
                z - deep / 2.0 - more,
                x + wide / 2.0 + more,
                z + deep / 2.0 + more,
            ])
        };
        let y = map::ground(Vec2::new(x, z));
        m.show(Mat::Concrete, plan(0.25), y - 0.4, y + 0.1);
        m.solid(
            if high > 1.5 { Mat::PaintGrey } else { Mat::Olive },
            plan(0.0),
            y,
            y + high,
        );
    }
    let x = BOARD.0[0];
    for z in [2192.6, 2196.8] {
        let p = Vec2::new(x + 0.15, z);
        m.solid(
            Mat::Charcoal,
            outdoors::round(p, 0.13, 8),
            map::ground(p) - 0.6,
            BOARD.2[0] + 0.1,
        );
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (pen, _) in PENS {
        s.lay(tile, Mat::Ivy, &wound(pen.to_vec()), 3);
    }
    for [x, z] in COURTS {
        let c = Vec2::new(x, z);
        let part = |[a0, l0, a1, l1]: [f32; 4]| {
            turned(
                [[a0, l0], [a1, l0], [a1, l1], [a0, l1]]
                    .map(|[a, l]| c + ACROSS * a + ALONG * l)
                    .to_vec(),
            )
        };
        s.lay(tile, Mat::Maroon, &part([-5.485, -11.885, 5.485, 11.885]), 4);
        for u in [-5.46, -4.115, 4.115, 5.46] {
            s.lay(tile, Mat::WhitePaint, &part([u - 0.03, -11.885, u + 0.03, 11.885]), 5);
        }
        for v in [-11.86, 11.86] {
            s.lay(tile, Mat::WhitePaint, &part([-5.485, v - 0.04, 5.485, v + 0.04]), 6);
        }
        for v in [-6.4, 6.4] {
            s.lay(tile, Mat::WhitePaint, &part([-4.115, v - 0.03, 4.115, v + 0.03]), 6);
        }
        s.lay(tile, Mat::WhitePaint, &part([-0.03, -6.4, 0.03, 6.4]), 5);
        // An M in orange beside the court.
        for (row, [from, to]) in runs('M') {
            let (u, v) = (7.95 - to as f32 * 0.22, -7.1 + row as f32 * 0.2);

            s.lay(
                tile,
                Mat::Charcoal,
                &part([u, v, u + (to - from) as f32 * 0.22, v + 0.2]),
                5,
            );
        }
    }
    s.lay(tile, Mat::Concrete, &wound(STAND.to_vec()), 4);
    // Walks: from the stand to the street and to the steps, and the pad between the northern pens and the car park.
    let line = |points: &[[f32; 2]]| points.iter().map(|&p| Vec2::from(p)).collect::<Vec<_>>();
    s.lay_path(
        tile,
        Mat::Concrete,
        &line(&[[-1008.6, 2211.6], [-991.6, 2211.6]]),
        3.2,
        3,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &line(&[[-1017.6, 2212.4], [-1019.9, 2212.4]]),
        3.4,
        3,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &outdoors::rect([-1023.2, 2117.4, -1017.2, 2122.2]),
        3,
    );
    // Lines of the car park.
    for i in 0..=17 {
        let z = 2091.2 + i as f32 * 2.85;
        s.lay_path(tile, Mat::WhitePaint, &line(&[[-1016.4, z], [-1011.2, z]]), 0.1, 4);
        if (5..=12).contains(&i) {
            s.lay_path(tile, Mat::WhitePaint, &line(&[[-1001.9, z], [-996.8, z]]), 0.1, 4);
        }
    }
}

pub fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    // Posts and wire of the fences.
    for (a, b, _) in fences() {
        let count = (a.distance(b) / 3.0).ceil() as usize;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            let y = map::ground(p);
            beam(s, C(0x25292c), lift(p, y), lift(p, y + HIGH), 0.06, 0.06);
            if i > 0 {
                let q = a.lerp(b, (i - 1) as f32 / count as f32);
                for high in [0.1, HIGH / 2.0, HIGH] {
                    beam(
                        s,
                        C(0x25292c),
                        lift(q, map::ground(q) + high),
                        lift(p, y + high),
                        0.035,
                        0.035,
                    );
                }
            }
        }
    }
    // Lamps over the courts, on arms toward them.
    for [x, z] in POLES {
        let p = Vec2::new(x, z);
        let y = map::ground(p);
        drum(s, steel, [x, z], (y + 3.0, 0.1), (y + 11.1, 0.06), 8, 0.0);
        let inward = if x < -1038.0 { ACROSS } else { -ACROSS };
        beam(
            s,
            steel,
            lift(p - ALONG * 0.9, y + 11.0),
            lift(p + ALONG * 0.9, y + 11.0),
            0.07,
            0.07,
        );
        for d in [-0.8, 0.0, 0.8] {
            let q = p + ALONG * d;
            beam(
                s,
                C(0xc9cfd2),
                lift(q + inward * 0.05, y + 11.25),
                lift(q + inward * 0.55, y + 11.12),
                0.4,
                0.2,
            );
            block(
                s,
                C(0xf6f3e6),
                lift(q + inward * 0.32, y + 11.06),
                way(inward),
                Vec3::new(0.36, 0.02, 0.32),
            );
        }
    }
    // The middle of each net.
    for [x, z] in COURTS {
        let c = Vec2::new(x, z);
        let y = map::ground(c);
        for i in 0..=40 {
            let p = c + ACROSS * (-6.4 + 12.8 * i as f32 / 40.0);
            beam(s, C(0x25292c), lift(p, y + 0.04), lift(p, y + 0.93), 0.012, 0.012);
        }
        for h in [0.15, 0.35, 0.55, 0.75] {
            beam(
                s,
                C(0x25292c),
                lift(c - ACROSS * 6.4, y + h),
                lift(c + ACROSS * 6.4, y + h),
                0.012,
                0.012,
            );
        }
    }
    // Frames under the bleachers.
    for ([x, z], long, rows) in BLEACHERS {
        let foot = map::ground(Vec2::new(x, z));
        let half = rows as f32 * 0.36;
        for i in 0..=3 {
            let z = z - long / 2.0 + 0.1 + (long - 0.2) * i as f32 / 3.0;
            let (a, b) = (Vec2::new(x - half + 0.1, z), Vec2::new(x + half - 0.2, z));
            beam(
                s,
                steel,
                lift(a, foot + 0.36),
                lift(b, foot + 0.36 + 0.2 * (rows - 1) as f32),
                0.05,
                0.05,
            );
            beam(s, steel, lift(a, foot), lift(a, foot + 0.38), 0.05, 0.05);
            beam(
                s,
                steel,
                lift(b, foot),
                lift(b, foot + 0.36 + 0.2 * (rows - 1) as f32),
                0.05,
                0.05,
            );
        }
    }
    // The board: two halves with the lines of the matches, and the name over it.
    let (a, b, [low, high]) = (Vec2::from(BOARD.0), Vec2::from(BOARD.1), BOARD.2);
    let long = (b - a).normalize();
    // The board angles slightly east as it runs south. Follow its face all the way across.
    let toward = way(-long.perp());
    let right = -way(long);
    let middle = (a + b) / 2.0;
    let wide = a.distance(b);
    block(
        s,
        C(0x1d2124),
        lift(middle, (low + high) / 2.0),
        way(long),
        Vec3::new(wide, high - low, 0.24),
    );
    let on = |x: f32, y: f32| lift(middle, y) + right * x + toward * 0.135;
    words(
        s,
        C(0xf5f5ef),
        "MACON TENNIS",
        lift(middle, high + 0.32) + toward * 0.05,
        right,
        Vec3::Y,
        0.075,
    );
    // Each half has a name column ending at the left edge of the first score box.
    let team = "MACON UNIVERSITY";
    let half = wide / 4.0;
    let score_left = -0.1 - 0.12;
    let label = (score_left - half) * 0.5;
    let pixel = (half + score_left - 0.16) / (team.len() * 6 - 1) as f32;
    for x in [-half, half] {
        for row in 0..3 {
            let y = high - 0.42 - row as f32 * 0.75;
            words(s, C(0xf2f0ea), team, on(x + label, y), right, Vec3::Y, pixel);
            words(s, C(0xf2f0ea), "GUEST", on(x + label, y - 0.36), right, Vec3::Y, 0.026);
            for i in 0..5 {
                for down in [0.0, 0.36] {
                    block(
                        s,
                        C(0x060708),
                        on(x - 0.1 + i as f32 * 0.36, y - down),
                        way(long),
                        Vec3::new(0.24, 0.27, 0.02),
                    );
                }
            }
        }
    }
}

#[test]
fn both_scoreboard_columns_face_the_courts() {
    let mut scene = Scene {
        appearance: Some(Box::default()),
        ..Scene::default()
    };
    draw(&mut scene);
    let (a, b) = (Vec2::from(BOARD.0), Vec2::from(BOARD.1));
    let long = (b - a).normalize();
    let mut counts = [0; 2];
    for &[x, y, z] in scene
        .appearance
        .unwrap()
        .signage
        .values()
        .flat_map(|batch| &batch.positions)
    {
        if y > BOARD.2[1] {
            continue;
        }
        let p = Vec2::new(x, z) - a;
        assert!((0.0..=a.distance(b)).contains(&p.dot(long)));
        assert!((0.10..0.17).contains(&p.dot(-long.perp())));
        counts[usize::from(p.dot(long) > a.distance(b) * 0.5)] += 1;
    }
    assert!(counts[0] > 0 && counts[0] == counts[1]);
}
