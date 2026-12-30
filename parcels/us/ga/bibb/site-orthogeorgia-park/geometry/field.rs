//! Claude Smith Field: its track, clay and grass, the fence round it, the boards behind the outfield, the masts and the trees.

use super::*;
use crate::map;

/// The fence from the eastern arm round the outfield to the western one. By the arm first, then on the map.
const LEFT: [[f32; 2]; 9] = [
    [32.0, 14.1],
    [38.0, 12.6],
    [46.0, 10.3],
    [52.0, 8.6],
    [60.0, 8.0],
    [70.0, 7.4],
    [80.0, 7.0],
    [89.0, 6.8],
    [96.5, 6.3],
];
const REST: [[f32; 2]; 12] = [
    [-1233.0, 2265.0],
    [-1234.0, 2273.0],
    [-1242.0, 2287.0],
    [-1256.0, 2301.0],
    [-1274.0, 2308.0],
    [-1306.0, 2308.0],
    [-1337.0, 2305.0],
    [-1352.0, 2301.0],
    [-1358.0, 2292.0],
    [-1358.0, 2278.0],
    [-1348.0, 2245.0],
    [-1346.0, 2234.0],
];

fn line() -> Vec<Vec2> {
    LEFT.iter()
        .map(|&[t, w]| arm(1.0, t, w))
        .chain(REST.iter().map(|&p| p.into()))
        .chain([arm(-1.0, 31.0, 14.1)])
        .collect()
}

/// The whole of the field, up to the seats.
static WHOLE: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| {
    let seats = [arm(-1.0, stand::LAST, 12.3)]
        .into_iter()
        .chain(stand::front(-0.1, 12.98))
        .chain([arm(1.0, stand::LAST, 12.3)]);
    turned(line().into_iter().chain(seats).collect())
});

/// The clay, with the two lines to the plate. The arc is 29 m from the mound.
fn clay() -> Vec<[f32; 2]> {
    let mound = Vec2::new(0.0, 18.0);
    let mut all: Vec<Vec2> = (0..=28)
        .map(|i| {
            let a = (15.0 + 150.0 * i as f32 / 28.0_f32).to_radians();
            let p = mound + Vec2::new(a.cos(), a.sin()) * 29.0;
            at(p.x, p.y)
        })
        .collect();
    all.extend([
        arm(-1.0, 22.0, 1.9),
        arm(-1.0, 22.0, 1.0),
        arm(-1.0, 4.0, 1.0),
        arm(1.0, 4.0, 1.0),
        arm(1.0, 22.0, 1.0),
        arm(1.0, 22.0, 1.9),
    ]);
    turned(all)
}

const INFIELD: [[f32; 2]; 10] = [
    [-3.5, 5.2],
    [3.5, 5.2],
    [15.8, 17.3],
    [13.2, 19.7],
    [13.2, 23.2],
    [2.8, 34.4],
    [-2.8, 34.4],
    [-13.2, 23.2],
    [-13.2, 19.7],
    [-15.8, 17.3],
];
/// The grass of the outfield, from the left field round to the right one.
const GRASS: [[f32; 2]; 22] = [
    [67.0, 64.6],
    [62.0, 73.0],
    [54.0, 84.0],
    [47.0, 93.0],
    [40.0, 99.0],
    [31.0, 105.0],
    [18.0, 110.0],
    [8.0, 110.4],
    [-3.0, 108.2],
    [-10.0, 105.6],
    [-20.0, 100.0],
    [-33.0, 93.0],
    [-46.0, 85.0],
    [-57.0, 77.0],
    [-63.0, 69.0],
    [-65.0, 63.0],
    [-64.0, 56.0],
    [-60.0, 48.4],
    [-50.5, 40.4],
    [-43.0, 33.0],
    [-36.0, 26.4],
    [-34.6, 24.9],
];

fn grass() -> Vec<[f32; 2]> {
    let left = [[7.6, 6.6], [40.0, 6.8], [50.0, 5.0], [60.0, 4.2], [75.0, 3.3]];
    turned(
        [arm(-1.0, 7.6, 6.6), arm(-1.0, 7.1, 0.9), arm(1.0, 7.1, 0.9)]
            .into_iter()
            .chain(left.iter().map(|&[t, w]| arm(1.0, t, w)))
            .chain(GRASS.iter().map(|&[u, v]| at(u, v)))
            .collect(),
    )
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &WHOLE, 2);
    s.lay(tile, Mat::Lawn, &grass(), 3);
    s.lay(tile, Mat::Coral, &clay(), 4);
    s.lay(tile, Mat::Lawn, &plan(&INFIELD), 5);
    s.lay(tile, Mat::Coral, &outdoors::round(at(0.0, 18.0), 2.8, 24), 6);
    // Behind the plate an apron of orange with the name on it, round the clay of the plate.
    let apron: Vec<[f32; 2]> = (0..=20)
        .map(|i| {
            let a = (-190.0 + 200.0 * i as f32 / 20.0_f32).to_radians();
            [a.cos() * 8.0, a.sin() * 8.0]
        })
        .chain([[5.7, 4.3], [-5.7, 4.3]])
        .collect();

    s.lay(tile, Mat::Charcoal, &plan(&apron), 5);
    s.lay(tile, Mat::Coral, &outdoors::round(at(0.0, 0.0), 4.3, 28), 6);
    s.signage(|s| {
        for (i, c) in "MACON".chars().enumerate() {
            let a: f32 = (-52.0_f32 + 20.8 * i as f32).to_radians();
            // Read from the seats: the first letter is at their left, which is the side of the left field.
            let middle = Vec2::new(-a.sin(), -a.cos()) * 6.15;
            let up = -middle.normalize();
            let right = Vec2::new(-up.y, up.x);
            for (mat, grow, layer) in [(Mat::WhitePaint, 0.07, 7), (Mat::Charcoal, 0.0, 8)] {
                for (row, [from, to]) in runs(c) {
                    let x = [from as f32 - 2.5, to as f32 - 2.5].map(|x| x * 0.27);
                    let y = (3.5 - row as f32) * 0.27;
                    let corner = |x: f32, y: f32| {
                        let p = middle + right * x + up * y;
                        [p.x, p.y]
                    };
                    s.lay(
                        tile,
                        mat,
                        &plan(&[
                            corner(x[0] - grow, y + grow),
                            corner(x[1] + grow, y + grow),
                            corner(x[1] + grow, y - 0.27 - grow),
                            corner(x[0] - grow, y - 0.27 - grow),
                        ]),
                        layer,
                    );
                }
            }
        }
    });
    let white = Mat::WhitePaint;
    // The lines, the plate, the bases and the plate of the pitcher.
    for (side, far) in [(1.0, 97.5), (-1.0, 90.0)] {
        s.lay(tile, white, &strip(side, [1.6, far], [-0.1, 0.0]), 7);
        s.lay(tile, white, &strip(side, [27.0, 27.43], [-0.45, -0.02]), 8);
    }
    s.lay(
        tile,
        white,
        &plan(&[[-0.22, 0.42], [0.22, 0.42], [0.22, 0.2], [0.0, 0.0], [-0.22, 0.2]]),
        8,
    );
    s.lay(
        tile,
        white,
        &plan(&[[0.0, 38.5], [0.3, 38.8], [0.0, 39.1], [-0.3, 38.8]]),
        8,
    );
    s.lay(
        tile,
        white,
        &plan(&[[-0.3, 18.36], [0.3, 18.36], [0.3, 18.5], [-0.3, 18.5]]),
        8,
    );
    for side in [-1.0, 1.0] {
        let [a, b] = [0.45, 1.67];
        for r in [
            [a, -1.1, a + 0.08, 0.75],
            [b - 0.08, -1.1, b, 0.75],
            [a, -1.1, b, -1.02],
            [a, 0.67, b, 0.75],
        ] {
            s.lay(
                tile,
                white,
                &plan(&[
                    [side * r[0], r[1]],
                    [side * r[2], r[1]],
                    [side * r[2], r[3]],
                    [side * r[0], r[3]],
                ]),
                7,
            );
        }
    }
}

/// The masts: foot, the height of their heads over the lab's floor, and how many rows of lamps.
const MASTS: [([f32; 2], f32); 8] = [
    ([-1307.4, 2184.6], 56.6),
    ([-1350.6, 2208.0], 56.3),
    ([-1265.8, 2212.6], 54.7),
    ([-1351.4, 2252.8], 54.7),
    ([-1230.6, 2268.6], 54.0),
    ([-1251.6, 2301.4], 54.4),
    ([-1257.4, 2304.6], 54.5),
    ([-1331.4, 2310.6], 55.2),
];
/// The board, and the dark screen behind the pitcher: both ends and from and to in height.
const BOARD: ([[f32; 2]; 2], [f32; 2]) = ([[-1232.6, 2273.8], [-1240.2, 2289.4]], [34.9, 39.2]);
const SCREEN: ([[f32; 2]; 2], [f32; 2]) = ([[-1259.6, 2310.0], [-1280.2, 2317.4]], [33.2, 40.0]);

pub fn build(m: &mut Model) {
    let line = line();
    for (i, w) in line.windows(2).enumerate() {
        // A gate stands open between the performance center and the corner.
        if i == 7 {
            continue;
        }
        let tall = if (8..17).contains(&i) { 2.6 } else { 1.35 };
        for (a, b) in outdoors::pieces(w, 6.0) {
            let long = (b - a).normalize() * 0.05;
            let [low, high] = [map::ground(a).min(map::ground(b)), map::ground(a).max(map::ground(b))];
            m.solid(
                Mat::Charcoal,
                Model::band(a - long, b + long, 0.16),
                low - 0.4,
                high + tall,
            );
            if tall > 2.0 {
                m.show(
                    Mat::Charcoal,
                    Model::band(a - long, b + long, 0.2),
                    high + tall,
                    high + tall + 0.08,
                );
            }
        }
    }
    for ([x, z], _) in MASTS {
        let p = Vec2::new(x, z);
        let y = map::ground(p);
        m.solid(Mat::Concrete, outdoors::round(p, 0.45, 12), y - 0.6, y + 0.35);
        m.solid(Mat::Steel, outdoors::round(p, 0.3, 12), y + 0.35, y + 3.0);
    }
    for (ends, [low, high]) in [BOARD, SCREEN] {
        let [a, b] = ends.map(Vec2::from);
        // The ground behind them rises to where the panels are in the way.
        let back = {
            let n = (b - a).normalize().perp();
            if n.dot(PLATE - a) > 0.0 { -n } else { n }
        } * 0.15;
        m.edge(a + back, b + back, 0.8, map::ground(a).min(map::ground(b)) - 0.4, high);
        for f in [0.08, 0.36, 0.64, 0.92] {
            let p = a.lerp(b, f);
            m.solid(
                Mat::Metal,
                Model::band(p - (b - a).normalize() * 0.15, p + (b - a).normalize() * 0.15, 0.3),
                map::ground(p) - 0.6,
                low,
            );
        }
    }
    // The poles at the ends of the lines.
    for (s, t) in [(1.0, 97.9), (-1.0, 90.6)] {
        let p = arm(s, t, 0.0);
        m.solid(
            Mat::Yellow,
            outdoors::round(p, 0.09, 8),
            map::ground(p) - 0.4,
            map::ground(p) + 7.5,
        );
    }
}

pub fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    let heart = at(0.0, 30.0);
    for ([x, z], top) in MASTS {
        let p = Vec2::new(x, z);
        let y = map::ground(p);
        drum(s, steel, [x, z], (y + 3.0, 0.3), (top - 2.4, 0.15), 10, 0.0);
        drum(s, steel, [x, z], (top - 2.4, 0.15), (top, 0.12), 8, 0.0);
        let inward = (heart - p).normalize();
        let aside = inward.perp();
        for row in 0..3 {
            let high = top - 2.5 + row as f32 * 1.15;
            beam(
                s,
                steel,
                lift(p - aside * 2.6, high),
                lift(p + aside * 2.6, high),
                0.12,
                0.12,
            );
            for i in 0..6 {
                let q = p + aside * (-2.4 + i as f32 * 0.96);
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
    // Panels between the posts of both boards, and the words on them.
    for (i, (ends, [low, high])) in [BOARD, SCREEN].into_iter().enumerate() {
        let [a, b] = ends.map(Vec2::from);
        let long = b - a;
        let toward = {
            let n = long.normalize().perp();
            if n.dot(PLATE - a) > 0.0 { n } else { -n }
        };
        let slab = |s: &mut Scene, paint: Ink, [f0, f1]: [f32; 2], y: [f32; 2], out: f32, thick: f32| {
            let middle = a + long * (f0 + f1) / 2.0 + toward * out;
            block(
                s,
                paint,
                lift(middle, (y[0] + y[1]) / 2.0),
                way(long.normalize()),
                Vec3::new(long.length() * (f1 - f0), y[1] - y[0], thick),
            );
        };
        // To the right for somebody who looks at it from the plate.
        let right = Vec3::Y.cross(way(toward)).normalize();
        slab(s, C(0x1d2124), [0.0, 1.0], [low, high], 0.0, 0.5);
        let face = |f: f32, y: f32| lift(a + long * f + toward * 0.28, y);
        if i == 0 {
            slab(s, C(0xf5f5ef), [0.0, 1.0], [high, high + 0.12], 0.0, 0.56);
            slab(s, C(0x22262a), [0.22, 0.78], [high + 0.12, high + 1.0], 0.0, 0.3);

            words(
                s,
                C(0xf2f0ea),
                "MACON PANDAS",
                lift(a + long * 0.5 + toward * 0.18, high + 0.55),
                right,
                Vec3::Y,
                0.09,
            );
            let from = |x: f32| if right.dot(way(long)) > 0.0 { x } else { 1.0 - x };

            for (text, y) in [("GUEST", 2.6), ("MACON", 1.7)] {
                words(s, C(0xf2f0ea), text, face(from(0.13), low + y), right, Vec3::Y, 0.06);
                for k in 0..10 {
                    slab(
                        s,
                        C(0x060708),
                        [from(0.3 + k as f32 * 0.066) - 0.02, from(0.3 + k as f32 * 0.066) + 0.02],
                        [low + y - 0.28, low + y + 0.28],
                        0.26,
                        0.03,
                    );
                }
            }
            words(
                s,
                C(0xf2f0ea),
                "1 2 3 4 5 6 7 8 9",
                face(from(0.56), low + 3.4),
                right,
                Vec3::Y,
                0.075,
            );
            words(
                s,
                C(0xf2f0ea),
                "BALL   STRIKE   OUT",
                face(0.5, low + 0.7),
                right,
                Vec3::Y,
                0.07,
            );
        }
        for f in [0.08, 0.36, 0.64, 0.92] {
            let p = a + long * f - toward * 0.35;
            beam(s, M(Mat::Metal), lift(p, low - 0.4), lift(p, high), 0.2, 0.2);
        }
    }
    // A net from the front of the seats up to a line between posts.
    let posts: Vec<Vec2> = stand::front(-0.05, 12.8).into();
    for p in &posts {
        beam(s, C(0x23272b), lift(*p, 32.5), lift(*p, 41.5), 0.16, 0.16);
    }
    for w in posts.windows(2) {
        beam(s, C(0x23272b), lift(w[0], 41.4), lift(w[1], 41.4), 0.03, 0.03);
    }
}
