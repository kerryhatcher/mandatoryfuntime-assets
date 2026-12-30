//! Both pitches with their goals, the shelters, the board, the masts, the fences, the hedge and the tables by the house.

use super::*;

/// The second pitch, whose lines are worn. It lies nearly square to the map.
const SECOND: (Vec2, Vec2, Vec2) = (
    Vec2::new(-550.1, 1958.2),
    Vec2::new(0.99988, -0.0155),
    Vec2::new(0.0155, 0.99988),
);
/// Half the length and the width of each.
const HALVES: [[f32; 2]; 2] = [[52.45, 34.3], [51.0, 32.4]];

/// The masts: place, height of the head, and whether it is for the second pitch.
pub const MASTS: [([f32; 2], f32, bool); 10] = [
    ([-694.6, 1916.4], 37.4, false),
    ([-729.1, 1924.0], 37.2, false),
    ([-661.4, 1922.0], 36.6, false),
    ([-721.3, 2022.1], 37.9, false),
    ([-691.3, 2018.0], 37.7, false),
    ([-655.1, 2011.7], 37.4, false),
    ([-602.5, 1922.5], 41.5, true),
    ([-602.9, 1998.5], 42.4, true),
    ([-500.7, 2008.7], 43.6, true),
    ([-494.6, 1922.0], 40.6, true),
];
/// Goals: the middle of the mouth, the way out of it into the field, half its width and its height.
const GOALS: [(Vec2, Vec2, f32, f32); 6] = [
    (Vec2::new(-741.85, 1976.65), U, 3.66, 2.44),
    (Vec2::new(-637.15, 1970.05), Vec2::new(-U.x, -U.y), 3.66, 2.44),
    (Vec2::new(-596.4, 1959.2), Vec2::X, 3.66, 2.44),
    (Vec2::new(-609.2, 1983.4), Vec2::NEG_X, 3.66, 2.44),
    (Vec2::new(-550.8, 1924.2), Vec2::Y, 1.5, 1.6),
    (Vec2::new(-553.0, 1994.4), Vec2::NEG_Y, 1.5, 1.6),
];
/// Bleachers of metal: the middle, the way that people look, how long, and how many rows.
const BLEACHERS: [(Vec2, Vec2, f32, usize); 4] = [
    (Vec2::new(-632.6, 1947.0), Vec2::new(-U.x, -U.y), 4.7, 3),
    (Vec2::new(-631.2, 1959.3), Vec2::new(-U.x, -U.y), 4.7, 3),
    (Vec2::new(-536.4, 1996.6), Vec2::NEG_Y, 4.6, 4),
    (Vec2::new(-576.3, 2007.2), Vec2::NEG_Y, 4.6, 4),
];
/// The shelters of the teams: the middle of each and how long it is.
const SHELTERS: [(Vec2, f32); 2] = [(Vec2::new(-699.5, 2013.1), 8.2), (Vec2::new(-680.35, 2012.0), 8.2)];
/// Boxes on the ground by the second pitch: place, size and height.
const BOXES: [([f32; 2], [f32; 3], Mat); 3] = [
    ([-596.5, 2003.6], [2.1, 2.1, 1.9], Mat::PaintGrey),
    ([-589.7, 2004.1], [2.3, 1.9, 1.7], Mat::Olive),
    ([-576.2, 1999.9], [2.4, 2.4, 1.5], Mat::Green),
];

/// The board at the south-east corner: both ends, from and to in height, and the piers under it.
pub const BOARD: [Vec2; 2] = [Vec2::new(-628.0, 2004.7), Vec2::new(-625.0, 1997.8)];
pub const PANEL: [f32; 2] = [21.2, 24.6];

/// Shrubs: place, size, height. Those behind the shelters are tall and pointed.
pub static SHRUBS: [[f32; 4]; 20] = [
    [-702.0, 2016.4, 1.0, 3.2],
    [-700.0, 2016.5, 1.0, 3.4],
    [-697.9, 2016.7, 1.0, 3.3],
    [-695.8, 2017.6, 1.0, 3.5],
    [-694.0, 2019.1, 1.0, 3.4],
    [-691.9, 2020.0, 1.0, 3.6],
    [-689.7, 2019.4, 1.0, 3.5],
    [-687.9, 2018.2, 1.0, 3.4],
    [-686.1, 2016.5, 1.0, 3.3],
    [-684.3, 2015.2, 1.0, 3.5],
    [-682.4, 2014.7, 1.0, 3.2],
    [-680.4, 2014.5, 1.0, 3.4],
    [-678.3, 2014.3, 1.0, 3.3],
    [-676.4, 2014.0, 1.0, 3.0],
    [-719.0, 1929.9, 0.7, 2.1],
    [-719.2, 1932.2, 0.7, 2.2],
    [-746.6, 1934.0, 0.8, 0.0],
    [-745.6, 2017.6, 0.9, 0.0],
    [-746.8, 2016.0, 0.8, 0.0],
    [-745.4, 2023.4, 0.8, 0.0],
];
/// Piers of brick at the ways in from the car park.
const PIERS: [[f32; 2]; 3] = [[-748.7, 1934.6], [-748.6, 1938.9], [-743.4, 2020.4]];
/// Round tables, each with four seats.
const TABLES: [[f32; 2]; 4] = [[-743.3, 1931.6], [-740.4, 1931.5], [-737.2, 1931.4], [-734.4, 1931.0]];
/// Fences of black wire.
const FENCES: [&[[f32; 2]]; 2] = [
    &[[-748.6, 1939.5], [-745.0, 1989.0], [-743.5, 2019.9]],
    &[[-684.0, 1930.4], [-630.0, 1927.1], [-624.6, 2005.3]],
];
const HIGH: f32 = 1.5;
const HEDGE: [&[[f32; 2]]; 2] = [
    &[[-749.0, 1926.0], [-731.0, 1925.6]],
    &[[-727.0, 1925.5], [-710.4, 1925.0]],
];
/// The walk from the car park past the house to the ramp, with its square for the tables; the slab behind the stand; and the way between them.
const WALKS: [&[[f32; 2]]; 3] = [
    &[
        [-750.0, 1935.4],
        [-745.2, 1934.6],
        [-745.2, 1930.2],
        [-730.4, 1929.4],
        [-730.0, 1934.2],
        [-716.6, 1933.8],
        [-712.8, 1933.2],
        [-712.6, 1935.4],
        [-750.0, 1937.9],
    ],
    &[[-706.0, 1918.0], [-685.6, 1916.7], [-685.0, 1928.5], [-705.5, 1929.0]],
    &[
        [-718.2, 1934.2],
        [-707.0, 1925.2],
        [-705.4, 1925.2],
        [-705.4, 1927.2],
        [-714.8, 1934.2],
    ],
];

/// The posts of the net behind the eastern goal.
fn net() -> [Vec2; 4] {
    [[4.0, -9.0], [6.4, -5.0], [6.6, 5.6], [4.4, 9.6]].map(|[u, v]| at(HALVES[0][0] + u, v))
}
fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&p| p.into()).collect()
}

pub fn build(m: &mut Model) {
    for ([x, z], ..) in MASTS {
        let p = Vec2::new(x, z);
        m.solid(
            Mat::Steel,
            outdoors::round(p, 0.24, 12),
            map::ground(p) - 0.6,
            map::ground(p) + 3.0,
        );
    }
    for (c, out, half, high) in GOALS {
        let side = out.perp();
        let y = map::ground(c);
        let (deep, back) = (high * 0.8, -out);
        for d in [-half, half] {
            let p = c + side * d;
            m.solid(Mat::Trim, outdoors::round(p, 0.06, 8), map::ground(p) - 0.2, y + high);
            m.edge(p, p + back * deep, 0.08, y - 0.4, y + high);
        }
        // The net leans into the goal from the back.
        let lean = back * high * 0.62;
        // Nobody can stand under the bar of the small ones.
        let (lean, thick) = if high < 1.9 {
            (back * deep * 0.48, deep * 1.05)
        } else {
            (lean, high * 0.38)
        };
        m.edge(c - side * half + lean, c + side * half + lean, thick, y - 0.4, y + high);
        m.show(
            Mat::Trim,
            Model::band(c - side * (half - 0.05), c + side * (half - 0.05), 0.12),
            y + high - 0.12,
            y + high,
        );
    }
    for (c, out, long, rows) in BLEACHERS {
        let half = rows as f32 * 0.36;
        let side = out.perp() * long / 2.0;
        let foot = map::ground(c);
        for k in 0..rows {
            let front = c + out * (half - k as f32 * 0.72 - 0.14);
            let seat = foot + 0.43 + 0.2 * k as f32;
            m.show(
                Mat::Metal,
                wound(Model::band(front - side, front + side, 0.27)),
                seat - 0.04,
                seat,
            );
            if k > 0 {
                let step = front + out * 0.36;
                m.show(
                    Mat::Metal,
                    wound(Model::band(step - side, step + side, 0.27)),
                    seat - 0.44,
                    seat - 0.4,
                );
            }
        }
        m.edge(
            c - out * half,
            c + out * half,
            long,
            foot - 0.5,
            foot + 0.6 + 0.2 * rows as f32,
        );
    }
    for (c, long) in SHELTERS {
        let (half, foot) = (U * long / 2.0, map::ground(c));
        // Closed behind and at the ends, open to the pitch, with a bench along the back.
        m.solid(
            Mat::Charcoal,
            wound(Model::band(c - half + V * 1.15, c + half + V * 1.15, 0.06)),
            foot - 0.4,
            foot + 2.2,
        );
        for e in [-1.0, 1.0] {
            let p = c + half * e * 0.99;
            m.solid(
                Mat::Charcoal,
                wound(Model::band(p - V * 0.4, p + V * 1.12, 0.06)),
                foot - 0.4,
                foot + 2.2,
            );
        }
        m.solid(
            Mat::Metal,
            wound(Model::band(
                c - half * 0.95 + V * 0.82,
                c + half * 0.95 + V * 0.82,
                0.42,
            )),
            foot + 0.38,
            foot + 0.46,
        );
        m.edge(
            c - half * 0.95 + V * 0.82,
            c + half * 0.95 + V * 0.82,
            0.42,
            foot - 0.3,
            foot + 0.6,
        );
        m.show(
            Mat::Charcoal,
            wound(Model::band(c - half * 1.03, c + half * 1.03, 2.5)),
            foot + 2.35,
            foot + 2.45,
        );
    }
    for ([x, z], [wide, deep, high], mat) in BOXES {
        let y = map::ground(Vec2::new(x, z));
        let part = |more: f32| {
            outdoors::rect([
                x - wide / 2.0 - more,
                z - deep / 2.0 - more,
                x + wide / 2.0 + more,
                z + deep / 2.0 + more,
            ])
        };
        m.solid(mat, part(0.0), y - 0.5, y + high);
        m.show(Mat::Trim, part(0.05), y + high, y + high + 0.06);
    }
    for [x, z] in PIERS {
        let p = Vec2::new(x, z);
        let y = map::ground(p);
        m.solid(
            Mat::RedBrick,
            outdoors::rect([x - 0.4, z - 0.4, x + 0.4, z + 0.4]),
            y - 0.5,
            y + 2.0,
        );
        m.show(
            Mat::Stone,
            outdoors::rect([x - 0.47, z - 0.47, x + 0.47, z + 0.47]),
            y + 2.0,
            y + 2.12,
        );
    }
    let along = (BOARD[1] - BOARD[0]).normalize();
    for f in [0.17, 0.83] {
        let p = BOARD[0].lerp(BOARD[1], f);
        m.solid(
            Mat::RedBrick,
            wound(Model::band(p - along * 0.5, p + along * 0.5, 0.9)),
            map::ground(p) - 0.6,
            PANEL[0],
        );
    }
    for [x, z] in TABLES {
        let p = Vec2::new(x, z);
        let y = map::ground(p);
        m.show(Mat::Charcoal, outdoors::round(p, 0.55, 12), y + 0.7, y + 0.75);
        m.show(Mat::Charcoal, outdoors::round(p, 0.05, 6), y, y + 0.7);
        for i in 0..4 {
            let q = p + Vec2::from_angle((i as f32 + 0.5) * std::f32::consts::FRAC_PI_2) * 0.85;
            m.show(Mat::Charcoal, outdoors::round(q, 0.2, 8), y + 0.41, y + 0.45);
            m.show(Mat::Charcoal, wound(Model::band(p, q, 0.05)), y + 0.12, y + 0.17);
            m.show(Mat::Charcoal, outdoors::round(q, 0.03, 6), y, y + 0.41);
        }
        m.edge(p - Vec2::X * 0.85, p + Vec2::X * 0.85, 1.7, y - 0.3, y + 0.8);
    }
    for p in net() {
        m.solid(
            Mat::Charcoal,
            outdoors::round(p, 0.07, 8),
            map::ground(p) - 0.3,
            map::ground(p) + 5.0,
        );
    }
    for fence in FENCES {
        for (a, b) in outdoors::pieces(&line(fence), 6.0) {
            let [low, high] = [map::ground(a).min(map::ground(b)), map::ground(a).max(map::ground(b))];
            m.edge(a, b, 0.08, low - 0.4, high + HIGH);
        }
    }
    for hedge in HEDGE {
        for (a, b) in outdoors::pieces(&line(hedge), 3.0) {
            let long = (b - a).normalize() * 0.05;
            m.solid(
                Mat::DarkLeaf,
                wound(Model::band(a - long, b + long, 0.9)),
                map::ground(a).min(map::ground(b)) - 0.3,
                map::ground(a).max(map::ground(b)) + 1.3,
            );
        }
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (i, (&(c, u, v), [l, w])) in [(MIDDLE, U, V), SECOND].iter().zip(HALVES).enumerate() {
        let part = |[a0, b0, a1, b1]: [f32; 4]| {
            turned(
                [[a0, b0], [a1, b0], [a1, b1], [a0, b1]]
                    .map(|[a, b]| c + u * a + v * b)
                    .to_vec(),
            )
        };
        s.lay(tile, Mat::Lawn, &part([-l - 2.5, -w - 3.0, l + 2.5, w + 3.0]), 2);
        // The lines of the second pitch are thinner, as they are worn.
        let t = if i == 0 { 0.06 } else { 0.03 };
        let mut mark = |r: [f32; 4], layer: u8| s.lay(tile, Mat::WhitePaint, &part(r), layer.into());
        for e in [-w, w] {
            mark([-l, e - t, l, e + t], 3);
        }
        for e in [-l, 0.0, l] {
            mark([e - t, -w, e + t, w], 4);
        }
        for e in [-1.0, 1.0] {
            for (deep, half) in [(16.5, 20.15), (5.5, 9.15)] {
                let inner = e * (l - deep);
                mark([inner - t, -half, inner + t, half], 4);
                for z in [-half, half] {
                    mark([inner.min(e * l), z - t, inner.max(e * l), z + t], 3);
                }
            }
            mark([e * (l - 11.0) - 0.11, -0.11, e * (l - 11.0) + 0.11, 0.11], 4);
        }
        let mut arc = |a: f32, from: f32, to: f32, r: f32| {
            let count = ((to - from).abs() * r / 0.9).ceil() as usize;
            let points = |i: usize| {
                let g = from + (to - from) * i as f32 / count as f32;
                c + u * (a + r * g.cos()) + v * r * g.sin()
            };
            let round: Vec<Vec2> = (0..=count).map(points).collect();
            s.lay_path(tile, Mat::WhitePaint, &round, t * 2.0, 5);
        };
        arc(0.0, 0.0, std::f32::consts::TAU, 9.15);
        arc(l - 11.0, std::f32::consts::PI - 0.92, std::f32::consts::PI + 0.92, 9.15);
        arc(11.0 - l, -0.92, 0.92, 9.15);
    }
    for walk in WALKS {
        s.lay(tile, Mat::Concrete, &wound(walk.to_vec()), 3);
    }
    s.lay(tile, Mat::Concrete, &plan([8.2, -40.0, 11.4, -38.2]), 3);
    // Mulch among the shrubs behind the shelters, and turf before them.
    s.lay(
        tile,
        Mat::Mulch,
        &wound(vec![
            [-703.0, 2015.6],
            [-695.0, 2014.2],
            [-684.6, 2013.2],
            [-675.6, 2013.0],
            [-676.0, 2015.0],
            [-685.0, 2017.6],
            [-689.5, 2020.6],
            [-692.0, 2021.2],
            [-695.0, 2020.0],
            [-698.5, 2017.8],
        ]),
        3,
    );
    s.lay(
        tile,
        Mat::Green,
        &wound(vec![
            [-704.0, 2011.0],
            [-676.2, 2009.4],
            [-676.2, 2013.2],
            [-684.4, 2013.4],
            [-695.2, 2014.4],
            [-703.8, 2014.6],
        ]),
        4,
    );
    // The worn track between the pitches.
    s.lay_path(
        tile,
        Mat::Dirt,
        &line(&[
            [-615.2, 1931.0],
            [-614.6, 1945.0],
            [-614.8, 1966.0],
            [-614.0, 1990.0],
            [-612.6, 2000.0],
            [-618.0, 2007.4],
            [-628.0, 2010.2],
        ]),
        2.6,
        3,
    );
}

pub fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    let black = C(0x25292c);
    for ([x, z], tall, second) in MASTS {
        let p = Vec2::new(x, z);
        let inward = (if second { SECOND.0 } else { MIDDLE } - p).normalize();
        let aside = inward.perp();
        drum(s, steel, [x, z], (map::ground(p) + 3.0, 0.24), (tall, 0.12), 10, 0.0);
        for row in 0..2 {
            let high = tall - 1.2 + row as f32 * 1.1;
            beam(
                s,
                steel,
                lift(p - aside * 2.2, high),
                lift(p + aside * 2.2, high),
                0.1,
                0.1,
            );
            for i in 0..5 {
                let q = p + aside * (-2.0 + i as f32);
                beam(
                    s,
                    C(0xc9cfd2),
                    lift(q + inward * 0.1, high + 0.3),
                    lift(q + inward * 0.5, high + 0.12),
                    0.5,
                    0.5,
                );
                beam(
                    s,
                    C(0xf6f3e6),
                    lift(q + inward * 0.5, high + 0.12),
                    lift(q + inward * 0.52, high + 0.11),
                    0.44,
                    0.44,
                );
            }
        }
    }
    // Nets of the goals: they hang from the bar over a shorter frame at the back.
    for (c, out, half, high) in GOALS {
        let side = out.perp();
        let y = map::ground(c);
        let deep = high * 0.8;
        let top = high * 0.35;
        let white = C(0xe8e9e6);
        let count = (half * 2.0 / 0.5).round() as usize;
        for i in 0..=count {
            let p = c + side * (half * 2.0 * i as f32 / count as f32 - half);
            let thick = if i == 0 || i == count { 0.05 } else { 0.012 };
            beam(
                s,
                white,
                lift(p - out * top, y + high - 0.06),
                lift(p - out * deep, y),
                thick,
                thick,
            );
            beam(
                s,
                white,
                lift(p, y + high - 0.06),
                lift(p - out * top, y + high - 0.06),
                thick,
                thick,
            );
        }
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let q = c - out * (top + (deep - top) * f);
            let h = y + (high - 0.06) * (1.0 - f) + 0.02;
            beam(
                s,
                white,
                lift(q - side * half, h),
                lift(q + side * half, h),
                0.015,
                0.015,
            );
            for d in [-half, half] {
                beam(s, white, lift(c + side * d, h), lift(q + side * d, h), 0.012, 0.012);
            }
        }
    }
    // A net of black wire on four posts behind the eastern goal.
    for w in net().windows(2) {
        for h in [2.0, 2.75, 3.5, 4.25, 5.0] {
            beam(
                s,
                black,
                lift(w[0], map::ground(w[0]) + h),
                lift(w[1], map::ground(w[1]) + h),
                0.015,
                0.015,
            );
        }
    }
    for fence in FENCES {
        for (a, b) in outdoors::pieces(&line(fence), 3.0) {
            beam(
                s,
                black,
                lift(a, map::ground(a)),
                lift(a, map::ground(a) + HIGH),
                0.06,
                0.06,
            );
            beam(
                s,
                black,
                lift(b, map::ground(b)),
                lift(b, map::ground(b) + HIGH),
                0.055,
                0.055,
            );
            for high in [0.12, 0.5, 0.85, 1.2, HIGH] {
                beam(
                    s,
                    black,
                    lift(a, map::ground(a) + high),
                    lift(b, map::ground(b) + high),
                    0.025,
                    0.025,
                );
            }
        }
    }
    for [x, z, size, tall] in SHRUBS {
        let p = Vec2::new(x, z);
        if tall > 0.0 {
            let y = map::ground(p);
            drum(
                s,
                C(0x2f4a30),
                [x, z],
                (y + 0.05, size * 0.85),
                (y + tall * 0.4, size * 0.7),
                9,
                x,
            );
            drum(
                s,
                C(0x35523a),
                [x, z],
                (y + tall * 0.4, size * 0.7),
                (y + tall, 0.06),
                9,
                x,
            );
        } else {
            outdoors::shrub(s, p, size, Mat::DarkLeaf);
        }
    }
    // The board, with an arch over it. People read it from the pitch.
    let [a, b] = BOARD;
    let long = (b - a).normalize();
    let toward = if long.perp().dot(MIDDLE - a) > 0.0 {
        long.perp()
    } else {
        -long.perp()
    };
    let right = Vec3::Y.cross(way(toward)).normalize();
    let middle = (a + b) / 2.0;
    let wide = a.distance(b);
    let [low, high] = PANEL;
    block(
        s,
        C(0x1d2124),
        lift(middle, (low + high) / 2.0),
        way(long),
        Vec3::new(wide, high - low, 0.4),
    );
    let on = |x: f32, y: f32| lift(middle, y) + right * x + way(toward) * 0.23;
    words(s, C(0xf2f0ea), "HOME", on(-2.5, high - 0.4), right, Vec3::Y, 0.05);
    words(s, C(0xf2f0ea), "GUEST", on(2.5, high - 0.4), right, Vec3::Y, 0.05);
    words(s, C(0xf2f0ea), "HALF", on(0.0, high - 1.45), right, Vec3::Y, 0.036);
    let mut lamp =
        |x: f32, y: f32, size: [f32; 2]| block(s, C(0x060708), on(x, y), way(long), Vec3::new(size[0], size[1], 0.03));
    for x in [-2.5, 2.5] {
        lamp(x, high - 1.05, [0.95, 0.7]);
        for row in 0..4 {
            lamp(x, high - 1.72 - row as f32 * 0.42, [0.6, 0.32]);
        }
    }
    lamp(0.0, high - 0.6, [2.0, 0.75]);
    lamp(0.0, high - 1.8, [0.4, 0.36]);
    for (row, text) in ["SHOTS", "SAVES", "CORNERS", "FOULS"].into_iter().enumerate() {
        for x in [-1.4, 1.4] {
            words(
                s,
                C(0xf2f0ea),
                text,
                on(x, high - 1.72 - row as f32 * 0.42),
                right,
                Vec3::Y,
                0.026,
            );
        }
    }
    let arch = |i: usize| {
        let x = wide * (i as f32 / 12.0 - 0.5);
        lift(middle, high + 1.35 - 0.75 * (2.0 * x / wide).powi(2)) + right * x
    };
    for i in 0..12 {
        beam(s, C(0xd9662c), arch(i), arch(i + 1), 0.9, 0.12);
    }
    for x in [-wide / 2.0 + 0.1, wide / 2.0 - 0.1] {
        let foot = lift(middle, high) + right * x;
        beam(s, C(0x1d2124), foot, foot + Vec3::Y * 0.7, 0.18, 0.18);
    }
    words(
        s,
        C(0xf2f0ea),
        "BETTS MU STADIUM",
        lift(middle, high + 1.18) + way(toward) * 0.08,
        right,
        Vec3::Y,
        0.058,
    );
}
