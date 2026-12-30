//! The hill: the old pool, the paths, the parking, the fences, the signs, the cannon, the piece of palisade and the sheds.

use super::*;

/// The old wading pool. `v` goes along it, to the deep end.
static POOL_SITE: LazyLock<Site> = LazyLock::new(|| Site::new(606.06, -1902.4, 144.9));
/// Its floor at the shallow end and at the deep one.
pub const POOL: [f32; 2] = [33.55, 33.1];
const BASIN: [f32; 4] = [-2.65, 2.2, 2.65, 18.5];
const RIM: [f32; 4] = [-4.6, 0.0, 4.6, 20.5];

/// The path from the visitor center up to the blockhouse.
const PATH: [Vec2; 9] = [
    vec2(579.8, -1919.5),
    vec2(576.3, -1912.0),
    vec2(568.6, -1904.4),
    vec2(561.0, -1896.0),
    vec2(554.9, -1887.6),
    vec2(553.3, -1881.5),
    vec2(556.4, -1874.6),
    vec2(567.6, -1860.4),
    vec2(564.6, -1858.4),
];
/// The walk from the street to the blockhouse, and those at the visitor center.
const EAST_WALK: [Vec2; 3] = [vec2(601.5, -1944.4), vec2(594.2, -1938.4), vec2(589.5, -1941.0)];
const FRONT_WALK: [Vec2; 2] = [vec2(544.2, -1839.0), vec2(554.6, -1846.7)];
const LOT_WALK: [Vec2; 7] = [
    vec2(540.5, -1857.5),
    vec2(535.5, -1851.5),
    vec2(533.3, -1848.6),
    vec2(539.5, -1846.6),
    vec2(543.9, -1840.6),
    vec2(548.0, -1835.0),
    vec2(550.6, -1832.0),
];
/// The parking, with its two ways to Fort Hill Street.
const LOT: [&[[f32; 2]]; 3] = [
    &[
        [519.0, -1839.5],
        [525.0, -1844.6],
        [532.0, -1847.4],
        [538.0, -1845.8],
        [542.6, -1840.2],
        [549.0, -1831.8],
        [526.0, -1816.6],
        [519.5, -1824.6],
        [521.5, -1830.0],
    ],
    &[
        [499.4, -1827.6],
        [519.0, -1840.4],
        [522.0, -1833.6],
        [511.5, -1826.0],
        [505.0, -1821.5],
    ],
    &[
        [507.4, -1817.0],
        [519.2, -1826.6],
        [526.4, -1817.0],
        [519.0, -1821.0],
        [511.4, -1812.0],
    ],
];
const FENCE: [Vec2; 15] = [
    vec2(573.6, -1850.3),
    vec2(625.4, -1887.4),
    vec2(612.1, -1909.0),
    vec2(600.6, -1926.8),
    vec2(593.4, -1937.4),
    vec2(577.2, -1961.0),
    vec2(561.0, -1983.5),
    vec2(551.0, -1994.5),
    vec2(512.0, -1966.5),
    vec2(501.4, -1958.7),
    vec2(456.0, -1924.5),
    vec2(455.6, -1902.0),
    vec2(502.0, -1840.0),
    vec2(554.9, -1876.2),
    vec2(558.9, -1869.0),
];
const LAST_FENCE: [Vec2; 2] = [vec2(558.9, -1869.0), vec2(573.6, -1850.3)];
const GATES: [Vec2; 3] = [vec2(566.4, -1859.5), vec2(593.7, -1937.0), vec2(506.6, -1962.6)];

const SHRUBS: [([f32; 2], f32); 7] = [
    ([582.0, -1919.6], 1.7),
    ([583.7, -1919.8], 1.3),
    ([555.9, -1851.2], 0.45),
    ([552.1, -1848.5], 0.45),
    ([548.5, -1990.0], 1.2),
    ([570.0, -1971.0], 1.0),
    ([566.0, -1977.0], 1.1),
];

const CANNON: Vec2 = vec2(570.8, -1938.6);
const FORT_FLAG: Vec2 = vec2(574.9, -1925.6);
const FLOODLIGHTS: [Vec2; 2] = [vec2(572.4, -1935.2), vec2(596.8, -1929.6)];
const PALISADE: [Vec2; 3] = [vec2(508.2, -1901.9), vec2(509.6, -1899.6), vec2(507.4, -1896.0)];
const WELL: Vec2 = vec2(544.6, -1878.4);
const SIGN: [Vec2; 2] = [vec2(523.9, -1816.0), vec2(526.1, -1813.2)];
/// Tables to eat at: place and the way of their boards.
const TABLES: [([f32; 2], f32); 5] = [
    ([574.6, -1958.8], 0.4),
    ([577.9, -1944.0], 1.0),
    ([569.0, -1941.6], 0.7),
    ([571.4, -1943.4], 2.2),
    ([575.9, -1946.6], 0.2),
];
/// Benches: place and the way that a sitter looks.
const SEATS: [([f32; 2], [f32; 2]); 4] = [
    ([584.4, -1925.6], [0.585, 0.811]),
    ([588.6, -1928.6], [0.585, 0.811]),
    ([566.0, -1900.4], [-0.7, 0.7]),
    ([582.6, -1937.2], [-0.585, -0.811]),
];
/// Boards on two posts, and what they say in one word.
const PANELS: [([f32; 2], [f32; 2]); 2] = [([557.6, -1888.4], [-0.75, 0.66]), ([551.6, -1891.0], [0.8, 0.6])];
const MARKERS: [([f32; 2], &str); 2] = [([516.0, -1966.4], "FORT HAWKINS"), ([519.6, -1969.0], "WAR OF 1812")];
const VETERANS: Vec2 = vec2(551.0, -1879.8);

/// The blacksmith's shed, the small one beside it, and the shelter: `u` along the front.
static SHEDS: LazyLock<[Site; 3]> = LazyLock::new(|| {
    [
        Site::new(505.4, -1933.3, -35.8),
        Site::new(492.95, -1929.35, -35.8),
        Site::new(573.4, -1880.9, 144.2),
    ]
});
const SMITHY: f32 = 40.55;
const SHED: f32 = 40.7;

fn oct([u0, v0, u1, v1]: [f32; 4], r: f32) -> Vec<[f32; 2]> {
    vec![
        [u0 + r, v0],
        [u1 - r, v0],
        [u1, v0 + r],
        [u1, v1 - r],
        [u1 - r, v1],
        [u0 + r, v1],
        [u0, v1 - r],
        [u0, v0 + r],
    ]
}
pub fn pool() -> Vec<[f32; 2]> {
    wound(POOL_SITE.outline(&oct(BASIN, 1.2)))
}
pub fn pool_floor() -> Floor {
    let way = POOL_SITE.at(0.0, 1.0) - POOL_SITE.at(0.0, 0.0);
    Floor {
        plan: pool(),
        at: POOL_SITE.p3(0.0, POOL[0], BASIN[1]),
        slope: way * (POOL[1] - POOL[0]) / (BASIN[3] - BASIN[1]),
        thick: 0.3,
    }
}

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance(vec2(545.0, -1900.0)) > 110.0 {
        return natural;
    }
    if let Some(y) = cabin::rim(p) {
        return y;
    }
    // The blockhouse stands in a hollow of the hill.
    let d = p - BLOCK.at(0.0, 4.45);
    let across = [BLOCK.at(1.0, 0.0), BLOCK.at(0.0, 1.0)].map(|q| d.dot(q - BLOCK.at(0.0, 0.0)).abs());
    if across[0].max(across[1]) < 7.4 {
        natural.min(38.08)
    } else {
        natural
    }
}

fn lines() -> [(&'static [Vec2], f32, Mat); 5] {
    [
        (&PATH, 1.5, Mat::Concrete),
        (&EAST_WALK, 1.8, Mat::RedPaver),
        (&FRONT_WALK, 1.5, Mat::Concrete),
        (&LOT_WALK, 1.5, Mat::Concrete),
        (&BRICKS, 3.0, Mat::RedPaver),
    ]
}
/// Bricks at the door of the blockhouse.
const BRICKS: [Vec2; 2] = [vec2(576.0, -1932.6), vec2(584.0, -1938.4)];

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The old court, and the bare clay and gravel near the gate.
    s.lay(
        tile,
        Mat::Asphalt,
        &[
            [577.0, -1884.6],
            [588.4, -1888.0],
            [596.0, -1881.0],
            [600.6, -1872.4],
            [589.6, -1864.6],
            [580.6, -1869.4],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Asphalt,
        &[
            [501.0, -1962.0],
            [512.0, -1966.0],
            [523.0, -1957.0],
            [527.0, -1945.0],
            [514.0, -1942.6],
            [506.0, -1950.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Dirt,
        &[
            [530.0, -1973.0],
            [548.0, -1970.0],
            [556.0, -1960.0],
            [553.0, -1950.0],
            [536.0, -1946.0],
            [525.0, -1956.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Dirt,
        &[
            [505.6, -1940.0],
            [510.0, -1938.6],
            [512.4, -1933.0],
            [509.4, -1929.4],
            [506.4, -1931.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Dirt,
        &[[515.4, -1905.4], [520.4, -1907.4], [523.4, -1904.0], [519.4, -1901.0]],
        1,
    );
    for part in LOT {
        s.lay(tile, Mat::Asphalt, part, 2);
    }
    for (line, wide, mat) in lines() {
        s.lay_path(tile, mat, line, wide, 3);
    }
    s.lay_path(
        tile,
        Mat::Concrete,
        &[vec2(554.0, -1846.4), vec2(556.0, -1847.7)],
        2.8,
        4,
    );
    // The flagstones round the pool, in eight pieces.
    let (rim, basin) = (
        oct(RIM, 0.3),
        oct(
            [BASIN[0] - 0.02, BASIN[1] - 0.02, BASIN[2] + 0.02, BASIN[3] + 0.02],
            1.2,
        ),
    );
    for i in 0..8 {
        let j = (i + 1) % 8;
        s.lay(
            tile,
            Mat::Cobble,
            &POOL_SITE.outline(&[rim[i], rim[j], basin[j], basin[i]]),
            2,
        );
    }
    // The places to park.
    let (a, way, across) = (vec2(547.6, -1831.6), vec2(-0.84, 0.545), vec2(-0.545, -0.84));
    for i in 0..8 {
        let p = a + way * 2.75 * i as f32;
        s.lay_path(tile, Mat::WhitePaint, &[p, p + across * 4.6], 0.1, 4);
    }
    for i in 0..6 {
        let p = vec2(526.0, -1840.6) + way * -2.75 * i as f32 + across * 1.0;
        if i > 0 {
            s.lay_path(tile, Mat::WhitePaint, &[p, p + across * 4.2], 0.1, 4);
        }
    }
}

fn fences() -> Vec<[Vec2; 2]> {
    let mut all = outdoors::with_gates(&FENCE, &GATES, 1.3);
    all.extend(outdoors::with_gates(&LAST_FENCE, &GATES, 1.1));
    all
}

fn stumps() -> [Vec2; 3] {
    [[0.0, 5.0], [0.0, 10.4], [0.0, 15.8]].map(|[u, v]| POOL_SITE.at(u, v))
}

pub fn build(m: &mut Model) {
    // Lamps under the roofs.
    m.light(SHEDS[0].at(0.0, 1.3), 42.6, 14_000.0, 7.0);
    m.light(SHEDS[2].at(0.0, 2.7), 37.0, 12_000.0, 7.0);
    for (p, high) in FLOODLIGHTS.iter().zip([10.3, 10.6]) {
        m.light(*p, map::ground(*p) + high - 0.4, 260_000.0, 26.0);
    }
}

/// A pole with a flag of stripes that hangs to one side.
pub fn flag(s: &mut Scene, p: Vec2, y: f32, high: f32, way: Vec2) {
    drum(s, C(0xc9ccce), [p.x, p.y], (y - 0.2, 0.05), (y + high, 0.03), 8, 0.0);
    lathe(
        s,
        C(0xc9a54a),
        [p.x, p.y],
        &[(y + high, 0.02), (y + high + 0.06, 0.07), (y + high + 0.13, 0.01)],
        8,
        0.0,
    );
    let d = way.normalize();
    let across = Vec3::new(d.x, -0.35, d.y);
    let at = |t: f32, h: f32| up2(p, y + high - 0.12) + across * t - Vec3::Y * h;
    let side = Vec3::new(-d.y, 0.0, d.x) * 1e4;
    const TALL: f32 = 0.95;
    for i in 0..13 {
        let (h0, h1) = (TALL * i as f32 / 13.0, TALL * (i + 1) as f32 / 13.0);
        let from = if i < 7 { 0.65 } else { 0.0 };
        for n in [side, -side] {
            sheet3(
                s,
                if i % 2 == 0 { C(0xa8303a) } else { WHITE },
                &[at(from, h0), at(1.6, h0), at(1.6, h1), at(from, h1)],
                n,
            );
        }
    }
    for n in [side, -side] {
        sheet3(
            s,
            C(0x2a3560),
            &[
                at(0.0, 0.0),
                at(0.65, 0.0),
                at(0.65, TALL * 7.0 / 13.0),
                at(0.0, TALL * 7.0 / 13.0),
            ],
            n,
        );
    }
}

pub fn draw(s: &mut Scene) {
    pool_walls(s);
    chain_link(s);
    signs(s);
    furniture_outside(s);
    old_things(s);
    sheds(s);
    for (p, high) in FLOODLIGHTS.iter().zip([10.3, 10.6]) {
        let y = map::ground(*p);
        drum(s, C(0xb9bcbc), [p.x, p.y], (y - 0.2, 0.13), (y + high, 0.08), 10, 0.0);
        let f = Face::new(up2(*p, y + high), vec2(0.0, 1.0).extend(0.0).xzy());
        slab(s, IRON, f, [-0.7, 0.7], [-0.05, 0.03], [-0.04, 0.04]);
        for u in [-0.6, 0.6] {
            slab(s, C(0x3a3c3e), f, [u - 0.22, u + 0.22], [0.03, 0.4], [-0.12, 0.2]);
            slab(s, M(Mat::LampWarm), f, [u - 0.18, u + 0.18], [0.07, 0.36], [0.2, 0.215]);
        }
    }
    flag(s, FORT_FLAG, map::ground(FORT_FLAG), 9.6, vec2(0.8, 0.6));
    for ([x, z], size) in SHRUBS {
        outdoors::shrub(s, vec2(x, z), size, Mat::DarkLeaf);
    }
}

fn pool_walls(s: &mut Scene) {
    let floor = pool_floor();
    let height = |p: Vec2| floor.at.y + (p - floor.at.xz()).dot(floor.slope);
    let ring = POOL_SITE
        .outline(&oct(BASIN, 1.2))
        .into_iter()
        .map(Vec2::from)
        .collect::<Vec<_>>();
    let middle = POOL_SITE.at(0.0, 10.4);
    let mut dice = Dice(8);
    let plan: Vec<_> = pool()
        .iter()
        .map(|&p| {
            let p = Vec2::from(p);
            up2(p, height(p))
        })
        .collect();
    sheet3(s, C(0x8d8279), &plan, up2(middle, 1e4));
    for i in 0..8 {
        let (a, b) = (ring[i], ring[(i + 1) % 8]);
        for (a, b) in outdoors::pieces(&[a, b], 0.55) {
            let (low, high) = (
                [a, b].map(|p| height(p) - 0.02),
                [a, b].map(|p| map::ground(p + (p - middle).normalize() * 0.4) + 0.05),
            );
            for k in 0..3 {
                let y = |j: usize, k: usize| low[j] + (high[j] - low[j]) * k as f32 / 3.0;
                let ink = [C(0x8f7358), C(0x7a6654), C(0xa0805a), C(0x6f5f52)][(dice.roll() * 3.99) as usize];
                sheet3(
                    s,
                    ink,
                    &[
                        up2(a, y(0, k)),
                        up2(b, y(1, k)),
                        up2(b, y(1, k + 1)),
                        up2(a, y(0, k + 1)),
                    ],
                    up2(middle, 33.6),
                );
            }
            // The edge of the flagstones, over the wall.
            let out = |p: Vec2| p + (p - middle).normalize() * 0.35;
            sheet3(
                s,
                C(0x9b8a76),
                &[
                    up2(a, high[0]),
                    up2(b, high[1]),
                    up2(out(b), high[1]),
                    up2(out(a), high[0]),
                ],
                up2(a, 1e4),
            );
        }
    }
    for p in stumps() {
        let y = height(p);
        lathe(
            s,
            C(0xb8ab92),
            [p.x, p.y],
            &[(y - 0.1, 0.2), (y + 0.42, 0.2), (y + 0.43, 0.01)],
            10,
            0.0,
        );
    }
}

fn chain_link(s: &mut Scene) {
    for [a, b] in fences() {
        for (p, q) in outdoors::pieces(&[a, b], 3.0) {
            let (from, to) = (up(p, 0.0), up(q, 0.0));
            for end in [from, to] {
                cube(
                    s,
                    IRON,
                    [end.x - 0.03, end.x + 0.03],
                    [end.y - 0.1, end.y + 1.95],
                    [end.z - 0.03, end.z + 0.03],
                );
            }
            beam(s, IRON, from + Vec3::Y * 1.88, to + Vec3::Y * 1.88, [0.04, 0.04]);
            beam(s, IRON, from + Vec3::Y * 0.08, to + Vec3::Y * 0.08, [0.012, 0.012]);
            // The mesh, with every tenth wire of the real one.
            let count = (p.distance(q) / 0.5).round().max(1.0) as usize;
            for i in 0..count {
                let [t, u] = [i, i + 1].map(|k| from.lerp(to, k as f32 / count as f32));
                for (low, high) in [(0.1, 0.98), (0.98, 1.86)] {
                    beam(s, C(0x8f9496), t + Vec3::Y * low, u + Vec3::Y * high, [0.009, 0.009]);
                    beam(s, C(0x8f9496), t + Vec3::Y * high, u + Vec3::Y * low, [0.009, 0.009]);
                }
            }
        }
    }
}

fn signs(s: &mut Scene) {
    // The sign of stone at the parking.
    let [a, b] = SIGN;
    let y = map::ground(a.midpoint(b));
    let f = Face::new(
        up2(a.midpoint(b), y),
        Vec3::new((b - a).normalize().y, 0.0, -(b - a).normalize().x),
    );
    let half = a.distance(b) / 2.0;
    let mut dice = Dice(1806);
    slab(
        s,
        C(0xc4bca8),
        f,
        [-half - 0.15, half + 0.15],
        [-0.3, 0.16],
        [-0.36, 0.36],
    );
    slab(s, C(0x6f6150), f, [-half, half], [0.16, 1.42], [-0.27, 0.27]);
    slab(
        s,
        C(0xc9c1ad),
        f,
        [-half - 0.08, half + 0.08],
        [1.42, 1.54],
        [-0.34, 0.34],
    );
    for side in [f, Face::new(f.p(0.0, 0.0, 0.0), -f.out)] {
        for row in 0..5 {
            let mut u = -half;
            while u < half - 0.05 {
                let w = (0.16 + 0.26 * dice.roll()).min(half - u);
                let v = 0.18 + 0.248 * row as f32;
                let ink = [C(0x8c7a60), C(0x7c7264), C(0x9c8462), C(0x6b6156)][(dice.roll() * 3.99) as usize];
                slab(s, ink, side, [u + 0.012, u + w - 0.012], [v, v + 0.225], [0.27, 0.295]);
                u += w;
            }
        }
        slab(
            s,
            C(0xb9b19d),
            side,
            [-half + 0.3, half - 0.3],
            [0.52, 1.1],
            [0.29, 0.33],
        );
        let p = side.p(0.0, 0.67, 0.342);
        s.letters(Mat::Charcoal, "FORT HAWKINS", p, side.right, side.out, 0.036);
    }
    // The two boards that lean back, and the bronze markers on their posts.
    for ([x, z], [ox, oz]) in PANELS {
        let p = vec2(x, z);
        let f = Face::new(up2(p, map::ground(p)), vec3(ox, 0.0, oz).normalize());
        for u in [-0.35, 0.35] {
            slab(s, BLACK, f, [u - 0.04, u + 0.04], [-0.2, 0.85], [-0.05, 0.03]);
        }
        let at = |u: f32, t: f32, d: f32| f.p(u, 0.75 + 0.42 * t + d * 0.8, 0.3 - 0.55 * t + d * 0.6);
        for (d, half, ink, toward) in [
            (0.0, 0.62, BLACK, 1e4),
            (-0.04, 0.62, BLACK, -1e4),
            (0.012, 0.56, C(0xd9c48c), 1e4),
        ] {
            let e = if half < 0.6 { 0.06 } else { 0.0 };
            sheet3(
                s,
                ink,
                &[
                    at(-half, e, d),
                    at(half, e, d),
                    at(half, 1.0 - e, d),
                    at(-half, 1.0 - e, d),
                ],
                f.p(0.0, toward, 0.0),
            );
        }
        sheet3(
            s,
            C(0x7fa07a),
            &[
                at(0.05, 0.15, 0.02),
                at(0.5, 0.15, 0.02),
                at(0.5, 0.6, 0.02),
                at(0.05, 0.6, 0.02),
            ],
            f.p(0.0, 1e4, 0.0),
        );
        sheet3(
            s,
            C(0x6a4b2c),
            &[
                at(-0.5, 0.78, 0.02),
                at(0.3, 0.78, 0.02),
                at(0.3, 0.88, 0.02),
                at(-0.5, 0.88, 0.02),
            ],
            f.p(0.0, 1e4, 0.0),
        );
    }
    for ([x, z], title) in MARKERS {
        let p = vec2(x, z);
        let f = Face::new(up2(p, map::ground(p)), vec3(-0.6, 0.0, -0.8).normalize());
        drum(
            s,
            C(0xaeb2b4),
            [x, z],
            (map::ground(p) - 0.2, 0.05),
            (map::ground(p) + 1.2, 0.05),
            8,
            0.0,
        );
        prism(
            s,
            C(0x26282a),
            f,
            &[
                [-0.53, 1.2],
                [0.53, 1.2],
                [0.53, 2.05],
                [0.3, 2.1],
                [0.16, 2.32],
                [-0.16, 2.32],
                [-0.3, 2.1],
                [-0.53, 2.05],
            ],
            [-0.03, 0.03],
        );
        for side in [f, Face::new(f.p(0.0, 0.0, 0.0), -f.out)] {
            disc(s, C(0xa9adb0), side, [0.0, 2.17], 0.1, 0.036);
            let at = side.p(0.0, 1.94, 0.036);
            s.letters(Mat::Trim, title, at, side.right, side.out, 0.0105);
            for i in 0..8 {
                panel(
                    s,
                    C(0x8d9092),
                    side,
                    [-0.46, 0.46 - 0.1 * (i % 3) as f32],
                    [1.84 - 0.07 * i as f32, 1.86 - 0.07 * i as f32],
                    0.036,
                );
            }
        }
    }
}

fn furniture_outside(s: &mut Scene) {
    let old = C(0x8c8474);
    for ([x, z], turn) in TABLES {
        let p = vec2(x, z);
        let way = Vec2::from_angle(turn);
        let y = map::ground(p);
        let at = |a: f32, b: f32, h: f32| up2(p + way * a + way.perp() * b, y + h);
        for b in [-0.28, 0.0, 0.28] {
            beam(s, old, at(-0.9, b, 0.72), at(0.9, b, 0.72), [0.25, 0.05]);
        }
        for b in [-0.62, 0.62] {
            beam(s, old, at(-0.9, b, 0.43), at(0.9, b, 0.43), [0.26, 0.05]);
        }
        for a in [-0.65, 0.65] {
            beam(s, old, at(a, -0.65, 0.38), at(a, 0.65, 0.38), [0.05, 0.1]);
            for w in [-1.0, 1.0] {
                beam(s, old, at(a, w * 0.5, 0.0), at(a, w * 0.22, 0.7), [0.05, 0.1]);
            }
        }
    }
    for ([x, z], [ox, oz]) in SEATS {
        outdoors::bench(s, vec2(x, z), vec2(ox, oz), Mat::Bark);
    }
    // The bench of granite for the veterans of Vietnam.
    let y = map::ground(VETERANS);
    let f = Face::new(up2(VETERANS, y), Vec3::X);
    let granite = C(0xa9a9aa);
    slab(s, granite, f, [-0.85, 0.85], [-0.2, 0.07], [-0.3, 0.38]);
    for u in [-0.78, 0.78] {
        slab(s, granite, f, [u - 0.14, u + 0.14], [0.07, 0.78], [-0.28, 0.34]);
        disc(s, BLACK, f, [u, 0.5], 0.09, 0.345);
    }
    slab(s, granite, f, [-0.64, 0.64], [0.4, 0.5], [-0.28, 0.3]);
    slab(s, granite, f, [-0.62, 0.62], [0.5, 1.28], [-0.28, -0.14]);
    for (text, v, pixel) in [("WELCOME HOME", 1.02, 0.0135), ("VIETNAM VETERANS", 0.78, 0.011)] {
        let at = f.p(0.0, v, -0.132);
        s.letters(Mat::Charcoal, text, at, f.right, f.out, pixel);
    }
    // A ring of stones for a fire.
    for i in 0..9 {
        let a = std::f32::consts::TAU * i as f32 / 9.0;
        let p = vec2(559.0, -1929.4) + Vec2::from_angle(a) * 0.65;
        block(
            s,
            C(0x7f7468),
            up(p, 0.08),
            Vec3::new(a.cos(), 0.0, a.sin()),
            Vec3::new(0.2, 0.2, 0.3),
        );
    }
}

fn old_things(s: &mut Scene) {
    // The cannon on its block of wood and its slab of concrete, which look up the hill.
    let y = map::ground(CANNON);
    let f = Face::new(up2(CANNON, y), vec3(0.811, 0.0, -0.585));
    slab(s, C(0xb3aa98), f, [-0.7, 0.9], [-0.2, 0.18], [-0.4, 0.4]);
    let wood = C(0x7a6450);
    for (i, far) in [0.8, 0.5, 0.25].into_iter().enumerate() {
        let v = 0.18 + 0.18 * i as f32;
        for d in [-0.27, 0.27] {
            slab(s, wood, f, [-0.62, far], [v, v + 0.17], [d - 0.08, d + 0.08]);
        }
    }
    slab(s, wood, f, [-0.55, 0.7], [0.18, 0.4], [-0.2, 0.2]);
    let (tail, mouth) = (f.p(0.62, 0.66, 0.0), f.p(-1.15, 0.9, 0.0));
    let way = (mouth - tail).normalize();
    for (from, to, wide) in [(0.0, 0.5, 0.27), (0.5, 1.2, 0.23), (1.2, 1.68, 0.19), (1.68, 1.8, 0.23)] {
        for turn in 0..2 {
            // Two square bars, one turned, look round.
            let side = way.cross(Vec3::Y).normalize();
            let over = side.cross(way);
            let (a, b) = if turn == 0 {
                (side, over)
            } else {
                ((side + over).normalize(), (over - side).normalize())
            };
            let (p, q) = (tail + way * from, tail + way * to);
            let w = wide * 0.46;
            for (n, t) in [(a, b), (b, a), (-a, b), (-b, a)] {
                sheet3(
                    s,
                    C(0x8c5236),
                    &[
                        p + n * w - t * w * 0.42,
                        q + n * w - t * w * 0.42,
                        q + n * w + t * w * 0.42,
                        p + n * w + t * w * 0.42,
                    ],
                    p + n * 1e4,
                );
            }
            for (c, n) in [(p, -way), (q, way)] {
                sheet3(
                    s,
                    C(0x7c4830),
                    &[
                        c - a * w - b * w * 0.42,
                        c + a * w - b * w * 0.42,
                        c + a * w + b * w * 0.42,
                        c - a * w + b * w * 0.42,
                    ],
                    c + n * 1e4,
                );
            }
        }
    }
    // The stones at the edge of the hollow behind it.
    let mut dice = Dice(11);
    for i in 0..16 {
        let p = BLOCK.at(-4.0 + 0.75 * i as f32, -3.1 - 0.25 * dice.roll());
        outdoors::boulder(s, p, map::ground(p) + 0.05, 0.22 + 0.16 * dice.roll());
    }
    // A corner of the palisade, of squared logs as long as those of the fort stood out of the ground.
    for w in PALISADE.windows(2) {
        let count = (w[0].distance(w[1]) / 0.23) as usize;
        for i in 0..count {
            let p = w[0].lerp(w[1], (i as f32 + 0.5) / count as f32);
            let y = map::ground(p);
            let f = Face::new(
                up2(p, y),
                Vec3::new((w[1] - w[0]).normalize().y, 0.0, -(w[1] - w[0]).normalize().x),
            );
            let ink = [C(0x7d7468), C(0x877e71), C(0x71685d)][(dice.roll() * 2.99) as usize];
            slab(
                s,
                ink,
                f,
                [-0.11, 0.11],
                [-0.2, 2.85 + 0.35 * dice.roll()],
                [-0.11, 0.11],
            );
        }
    }
    // Three poles that lean together over a frame of timbers.
    let y = map::ground(WELL);
    for i in 0..4 {
        let (a, b) = (
            i as f32 * std::f32::consts::FRAC_PI_2 + 0.4,
            (i + 1) as f32 * std::f32::consts::FRAC_PI_2 + 0.4,
        );
        let at = |a: f32| up2(WELL + Vec2::from_angle(a) * 1.75, y + 0.12);
        beam(s, C(0x7d6c54), at(a), at(b), [0.18, 0.3]);
    }
    s_dirt(s, y);
    for i in 0..3 {
        let a = std::f32::consts::TAU * i as f32 / 3.0 + 0.2;
        beam(
            s,
            C(0x6c5a44),
            up2(WELL + Vec2::from_angle(a) * 1.15, y),
            up2(WELL + Vec2::from_angle(a) * -0.12, y + 3.2),
            [0.12, 0.12],
        );
    }
}
fn s_dirt(s: &mut Scene, y: f32) {
    let f: Vec<_> = (0..4)
        .map(|i| {
            up2(
                WELL + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2 + 0.4) * 1.65,
                y + 0.1,
            )
        })
        .collect();
    sheet3(s, C(0x6b5238), &f, up2(WELL, 1e4));
}

fn sheds(s: &mut Scene) {
    let boards = [C(0xc09a5e), C(0xb58f55), C(0xc9a468)];
    // The blacksmith's: a room of boards, and an open front under the same roof.
    let site = &SHEDS[0];
    let (y, eave, ridge) = (SMITHY, 42.95, 44.15);
    let over = |u: f32| ridge - (ridge - eave) * u.abs() / 3.6;
    let clad = |s: &mut Scene, f: Face, [a, b]: [f32; 2], high: &dyn Fn(f32) -> f32| {
        let mut v = y - 0.5;
        let mut i = 0;
        while v < ridge {
            // Only as wide as the gable is at this height.
            let (mut p, mut q) = (a, b);
            while p < q && high(p) < v + 0.2 {
                p += 0.05;
            }
            while p < q && high(q) < v + 0.2 {
                q -= 0.05;
            }
            if q > p + 0.1 {
                slab(
                    s,
                    boards[i % 3],
                    f,
                    [p, q],
                    [v, v + 0.2],
                    [-0.05, 0.0 + 0.012 * (i % 2) as f32],
                );
            }
            v += 0.21;
            i += 1;
        }
    };
    clad(s, site.facing(2.6), [-3.0, 3.0], &over);
    clad(s, site.behind(7.5), [-3.0, 3.0], &over);
    clad(s, site.right(3.0), [2.6, 7.5], &|_| eave + 0.15);
    clad(s, site.left(-3.0), [-7.5, -2.6], &|_| eave + 0.15);
    site.cuboid(s, C(0x4d3a2a), [-0.9, 0.9], [y - 0.05, y + 2.1], [2.52, 2.57]);
    site.cuboid(s, PLANK, [-0.03, 0.03], [y, y + 2.1], [2.5, 2.52]);
    let f = site.facing(0.12);
    let mut v = eave;
    let mut i = 0;
    while v < ridge - 0.15 {
        let half = (ridge - v - 0.2) / (ridge - eave) * 3.6;
        if half > 0.1 {
            slab(
                s,
                boards[i % 3],
                f,
                [-half.min(3.2), half.min(3.2)],
                [v, v + 0.2],
                [-0.05, 0.0],
            );
        }
        v += 0.21;
        i += 1;
    }
    for u in [-2.9, 0.0, 2.9] {
        site.cuboid(s, PLANK, [u - 0.08, u + 0.08], [y - 0.4, eave + 0.1], [0.17, 0.33]);
    }
    site.cuboid(s, PLANK, [-3.0, 3.0], [eave - 0.1, eave + 0.08], [0.18, 0.32]);
    site.level(
        s,
        C(0x8a6f52),
        &[[-3.0, 0.1], [3.0, 0.1], [3.0, 2.6], [-3.0, 2.6]],
        y,
        true,
    );
    site.gable(
        s,
        [C(0x9a7258), C(0xb58f55), PLANK],
        [-3.6, -0.2, 3.6, 7.9],
        true,
        [eave, ridge],
        0.0,
    );
    // The small one, with a roof of metal and a ramp to its door.
    let site = &SHEDS[1];
    let y = SHED;
    site.cuboid(s, C(0xb0a58e), [-2.0, 2.0], [y - 0.4, y + 2.25], [0.0, 3.4]);
    for u in [-2.0, 2.0] {
        let gable = [[u, y + 2.24, 0.0], [u, y + 2.24, 3.4], [u, y + 3.1, 1.7]].map(|[u, y, v]| site.p3(u, y, v));
        sheet3(s, C(0xa89d86), &gable, site.p3(u * 1e4, y, 1.7));
    }
    site.gable(
        s,
        [C(0xa3a6a6), C(0x8c8f90), C(0xb0a58e)],
        [-2.15, -0.2, 2.15, 3.6],
        false,
        [y + 2.2, y + 3.17],
        0.0,
    );
    let f = site.facing(0.0);
    slab(s, C(0x8b6b48), f, [0.2, 1.3], [y + 0.05, y + 2.0], [0.0, 0.03]);
    slab(s, WHITE, f, [0.14, 1.36], [y + 2.0, y + 2.07], [0.0, 0.035]);
    let ramp = [
        [0.1, y + 0.04, 0.0],
        [1.4, y + 0.04, 0.0],
        [1.4, y - 0.12, -1.6],
        [0.1, y - 0.12, -1.6],
    ]
    .map(|[u, y, v]| site.p3(u, y, v));
    sheet3(s, C(0xa9997c), &ramp, site.p3(0.0, 1e4, 0.0));
    // The shelter on the old court: four posts under a roof of metal, half of it white.
    let site = &SHEDS[2];
    let y = map::ground(site.at(0.0, 2.7));
    for u in [-2.5, 2.5] {
        for v in [0.3, 5.1] {
            site.cuboid(
                s,
                C(0x8f7a5c),
                [u - 0.08, u + 0.08],
                [y - 0.4, y + 2.5],
                [v - 0.08, v + 0.08],
            );
        }
    }
    for v in [0.3, 5.1] {
        site.cuboid(s, C(0x8f7a5c), [-2.7, 2.7], [y + 2.42, y + 2.56], [v - 0.05, v + 0.05]);
    }
    for u in [-2.5, 0.0, 2.5] {
        site.cuboid(s, C(0x8f7a5c), [u - 0.04, u + 0.04], [y + 2.4, y + 2.52], [0.3, 5.1]);
    }
    for (v, ink) in [(-0.1, C(0xdcdedc)), (5.5, C(0x969a9c))] {
        site.slope(
            s,
            [ink, C(0xa8aaa8)],
            &[
                [-2.85, y + 2.55, v],
                [2.85, y + 2.55, v],
                [2.85, y + 3.3, 2.7],
                [-2.85, y + 3.3, 2.7],
            ],
        );
    }
}
