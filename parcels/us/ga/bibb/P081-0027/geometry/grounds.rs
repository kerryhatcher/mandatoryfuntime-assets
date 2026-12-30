//! The grounds of the three buildings: the terraces of the school of 1930, lawns, drives and car parks, the playground with its
//! shelter, the walls and steps along the bank at the west, lamps and trees. Places are on the map unless a `Site` is named.

use super::*;
use crate::city::world::parcel::vec2;
use outdoors::{bench, round, shrub};

/// The lot by the county's record.
#[rustfmt::skip]
pub const LOT: [[f32; 2]; 33] = [
    [-2103.2, 2016.8], [-2072.4, 2163.4], [-2030.8, 2134.3], [-1961.5, 2083.4], [-1871.0, 2017.3], [-1871.6, 2016.5], [-1893.3, 1985.9], [-1913.8, 1948.4], [-1957.8, 1865.6], [-1958.8, 1864.1], [-1972.5, 1873.3],
    [-1983.7, 1880.9], [-1996.2, 1889.4], [-2008.6, 1897.8], [-2026.2, 1909.7], [-2053.4, 1869.8], [-2056.4, 1871.9], [-2067.6, 1879.2], [-2040.0, 1920.2], [-2051.1, 1927.4], [-2061.2, 1933.9], [-2067.4, 1937.9],
    [-2083.5, 1948.6], [-2094.5, 1955.9], [-2106.2, 1963.7], [-2116.8, 1971.1], [-2128.3, 1979.0], [-2139.5, 1986.7], [-2144.5, 1990.1], [-2137.8, 2000.1], [-2136.1, 2008.3], [-2112.5, 1991.3], [-2107.0, 1998.9],
];

/// The terrace before the gymnasium and beside the school, in the places of the gymnasium, and the one at the east end, in those of
/// the school.
const WEST_TERRACE: [[f32; 4]; 3] = [
    [-6.9, -11.6, 29.36, 0.12],
    [WIDE_GYM, 0.12, 29.36, 6.6],
    [-6.9, 0.12, -0.06, 2.4],
];
const WIDE_GYM: f32 = gym::WIDE + 0.06;
const EAST_TERRACE: [f32; 4] = [school::LONG + 0.06, -0.3, 76.2, 21.0];

fn terraces() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = WEST_TERRACE
        .iter()
        .map(|&r| (area(&gym::SITE, r), school::TERRACE[0]))
        .collect();
    all.push((area(&school::SITE, EAST_TERRACE), school::TERRACE[1]));
    all
}

/// The height of a point of the ground grid, which is `natural` away from here: it is kept under the terraces and the floors.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let near =
        |site: &Site, r: [f32; 4], by: f32| contains(&area(site, [r[0] - by, r[1] - by, r[2] + by, r[3] + by]), p);
    if WEST_TERRACE.iter().any(|&r| near(&gym::SITE, r, 0.8)) || near(&school::SITE, EAST_TERRACE, 0.8) {
        natural.min(46.9)
    } else if near(&gym::SITE, [0.0, 0.0, gym::WIDE, gym::DEEP], 1.0) {
        natural.min(47.9)
    } else if near(&junior::SITE, junior::SHELL, 2.0) {
        natural.min(47.2)
    } else if near(&junior::SITE, junior::BOOKS, 1.5) {
        natural.min(49.5)
    } else {
        natural
    }
}

/// The car parks and drives that the map's roads do not cover.
const PARKING: [&[[f32; 2]]; 5] = [
    &[
        [-2053.0, 1946.0],
        [-2034.0, 1929.0],
        [-2027.0, 1928.0],
        [-2001.0, 1963.0],
        [-1987.5, 1957.5],
        [-1983.6, 1965.0],
        [-2008.0, 1981.5],
        [-2016.0, 1980.5],
        [-2022.0, 1984.0],
        [-2028.0, 1981.0],
        [-2050.0, 1953.0],
    ],
    &[
        [-1957.0, 1950.0],
        [-1944.0, 1946.0],
        [-1934.0, 1948.0],
        [-1922.0, 1960.0],
        [-1938.0, 1972.0],
        [-1949.0, 1973.0],
        [-1955.0, 1960.0],
    ],
    &[
        [-1936.0, 2001.0],
        [-1920.0, 1989.0],
        [-1908.0, 1992.0],
        [-1899.5, 2012.0],
        [-1917.0, 2025.0],
    ],
    &[
        [-2030.0, 1922.0],
        [-2013.0, 1911.0],
        [-2008.0, 1920.0],
        [-2028.0, 1927.0],
    ],
    &[
        [-2122.6, 1977.4],
        [-2107.2, 1967.0],
        [-2103.6, 1972.0],
        [-2119.0, 1982.6],
    ],
];
/// The beds in the car parks: middle, half length, half width.
const ISLANDS: [(Vec2, f32, f32); 5] = [
    (vec2(-2035.4, 1939.4), 5.2, 2.6),
    (vec2(-2022.6, 1957.8), 6.0, 2.7),
    (vec2(-2012.6, 1971.8), 5.2, 2.6),
    (vec2(-1919.5, 1992.0), 3.4, 1.2),
    (vec2(-1908.0, 2006.5), 8.0, 1.2),
];

const WALKS: [(&[Vec2], f32); 11] = [
    (
        &[
            vec2(-1983.0, 1966.8),
            vec2(-2009.0, 1983.0),
            vec2(-2017.0, 1982.0),
            vec2(-2025.0, 1986.0),
            vec2(-2030.0, 1983.0),
            vec2(-2051.0, 1954.0),
        ],
        1.6,
    ),
    (&[vec2(-1991.0, 1971.5), vec2(-1981.2, 2001.5)], 1.7),
    (&[vec2(-2010.4, 1983.4), vec2(-1992.4, 2009.4)], 1.7),
    (
        &[vec2(-2026.6, 1985.6), vec2(-2028.0, 1994.0), vec2(-2043.4, 2005.4)],
        2.2,
    ),
    (&[vec2(-2035.6, 1997.6), vec2(-2033.0, 1998.6)], 1.6),
    (&[vec2(-1996.8, 1935.4), vec2(-1997.0, 1941.0)], 1.4),
    (&[vec2(-2000.0, 1945.0), vec2(-2008.6, 1945.4)], 1.7),
    (&[vec2(-1976.0, 1940.8), vec2(-1999.4, 1959.8)], 1.9),
    (
        &[vec2(-1979.6, 2027.6), vec2(-1966.0, 2025.0), vec2(-1950.0, 2019.4)],
        1.7,
    ),
    (
        &[vec2(-1939.3, 2014.6), vec2(-1931.4, 2025.4), vec2(-1909.6, 2052.0)],
        3.0,
    ),
    (&[vec2(-2087.6, 2037.6), vec2(-2083.6, 2031.0)], 1.7),
];

/// The shelter by the playground, and the ground under the slides.
static SHELTER: LazyLock<Site> = LazyLock::new(|| Site::new(-2001.4, 1946.8, 11.5));
const SPAN: f32 = 6.95;
const PLAY: [[f32; 2]; 4] = [
    [-2000.9, 1925.4],
    [-1992.6, 1926.6],
    [-1993.6, 1935.8],
    [-2001.9, 1934.8],
];
const PAD: Vec2 = Vec2::new(-2039.0, 1992.6);
/// The yard for rubbish behind the car park.
const YARD: [Vec2; 4] = [
    vec2(-2019.4, 1912.6),
    vec2(-2012.6, 1909.4),
    vec2(-2007.0, 1917.6),
    vec2(-2009.8, 1921.6),
];

/// The lamps along the walks and in the car parks.
#[rustfmt::skip]
const LAMPS: [Vec2; 18] = [
    vec2(-2030.6, 1926.6), vec2(-2007.0, 1932.6), vec2(-1996.2, 1953.0), vec2(-1968.8, 1943.6), vec2(-1961.0, 1960.4), vec2(-2037.2, 1954.6), vec2(-2012.6, 1972.0), vec2(-2019.6, 2029.0), vec2(-1987.6, 2033.4),
    vec2(-2060.4, 2047.4), vec2(-2020.4, 2070.4), vec2(-2003.6, 2085.6), vec2(-1956.4, 2063.4), vec2(-1909.0, 2029.4), vec2(-1927.4, 2045.6), vec2(-2104.0, 2006.2), vec2(-1986.6, 1984.4), vec2(-1945.6, 2024.6),
];
const BENCHES: [(Vec2, Vec2); 3] = [
    (vec2(-2004.4, 1937.6), vec2(0.8, -0.6)),
    (vec2(-1990.4, 1937.4), vec2(-0.8, -0.6)),
    (vec2(-2041.8, 1997.0), vec2(0.5, -0.86)),
];
/// The sign at the way in from the avenue.
const SIGN: Vec2 = Vec2::new(-1923.9, 2050.8);

/// The wall along the bank at the west of the wing, in its places: from and to along `v`. There are steps between the parts.
const BANK: [[f32; 2]; 3] = [[24.0, 35.4], [43.0, 50.6], [53.6, 76.4]];
const BANK_U: [f32; 2] = [-3.7, -3.4];
const BANK_STEPS: [f32; 2] = [52.1, 77.9];

fn bank_top([a, b]: [f32; 2]) -> f32 {
    let places = (0..=16).flat_map(|i| {
        [BANK_U[0] - 1.2, BANK_U[0], BANK_U[1]].map(|u| junior::SITE.at(u, a + (b - a) * i as f32 / 16.0))
    });
    places.map(map::ground).fold(0.0, f32::max) + 0.12
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LOT.to_vec()), 1);
    // Bare earth where the grass has worn away, and leaves under the great oaks.
    for (at, r, mat) in [
        (vec2(-2079.0, 2078.0), 7.0, Mat::Dirt),
        (vec2(-2052.0, 2068.0), 5.0, Mat::Dirt),
        (vec2(-2066.8, 2059.6), 9.0, Mat::Mulch),
        (vec2(-1928.4, 2015.6), 8.0, Mat::Mulch),
        (vec2(-1941.2, 2026.0), 7.0, Mat::Mulch),
        (vec2(-1992.6, 1992.0), 3.4, Mat::Mulch),
    ] {
        s.lay(tile, mat, &round(at, r, 18), 2);
    }
    for part in PARKING {
        s.lay(tile, Mat::Asphalt, part, 4);
    }
    s.lay(
        tile,
        Mat::Concrete,
        &area(
            &junior::SITE,
            [
                junior::SHELL[0],
                junior::SHELL[1],
                junior::SHELL[2] + 0.8,
                junior::SHELL[3],
            ],
        ),
        4,
    );
    s.lay(tile, Mat::Asphalt, &area(&junior::SITE, [-3.4, 8.0, -0.02, 77.6]), 3);
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 5);
    }
    s.lay(tile, Mat::Concrete, &round(PAD, 3.2, 24), 5);
    s.lay(tile, Mat::Mulch, &PLAY, 3);
    s.lay(
        tile,
        Mat::Concrete,
        &area(&SHELTER, [-0.2, -0.2, SPAN + 0.2, SPAN + 0.2]),
        5,
    );
    for (at, long, wide) in ISLANDS {
        s.lay(tile, Mat::Concrete, &island(at, long + 0.15, wide + 0.15), 6);
        s.lay(tile, Mat::Mulch, &island(at, long, wide), 7);
    }
    // The lines between the places for cars, across the edges of the lots.
    let mut row = |a: Vec2, b: Vec2, count: usize, out: Vec2| {
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            s.lay(tile, Mat::WhitePaint, &Model::band(p, p + out, 0.1), 6);
        }
    };
    let along = (vec2(-2001.6, 1961.0) - vec2(-2026.0, 1929.6)).normalize();
    row(vec2(-2023.8, 1933.4), vec2(-2004.4, 1958.6), 11, -along.perp() * 4.8);
    row(vec2(-2047.4, 1956.4), vec2(-2030.4, 1979.6), 10, along.perp() * 4.8);
    row(vec2(-1917.8, 2023.2), vec2(-1901.6, 2011.2), 7, vec2(-2.9, -3.9));
    row(vec2(-2121.8, 1978.0), vec2(-2108.0, 1968.6), 6, vec2(2.7, 4.0));
}

/// A bed with round ends that lies as the buildings do.
fn island(at: Vec2, long: f32, wide: f32) -> Vec<[f32; 2]> {
    let along = Vec2::from_angle(-35.5f32.to_radians());
    let half = std::f32::consts::PI;
    (0..20)
        .map(|i| {
            let t = Vec2::from_angle(i as f32 * half / 10.0 + 0.01);
            let p = vec2(t.x * wide + (long - wide) * t.x.signum(), t.y * wide);
            (at + along * p.x + along.perp() * p.y).into()
        })
        .collect()
}

/// Shrubs: place, size and leaves.
#[rustfmt::skip]
const SHRUBS: [(Vec2, f32, Mat); 22] = [
    (vec2(-2037.6, 1940.8), 0.6, Mat::DarkLeaf), (vec2(-2035.0, 1939.0), 0.7, Mat::FreshLeaf), (vec2(-2032.8, 1937.6), 0.6, Mat::DarkLeaf), (vec2(-2025.6, 1959.8), 0.6, Mat::DarkLeaf), (vec2(-2019.6, 1955.8), 0.6, Mat::DarkLeaf),
    (vec2(-2014.6, 1973.4), 0.6, Mat::FreshLeaf), (vec2(-2010.4, 1970.4), 0.6, Mat::DarkLeaf), (vec2(-1951.6, 1973.8), 1.6, Mat::DarkLeaf), (vec2(-1953.6, 1975.6), 1.3, Mat::DarkLeaf), (vec2(-1993.6, 1990.6), 0.7, Mat::FreshLeaf),
    (vec2(-1991.8, 1993.4), 0.7, Mat::DarkLeaf), (vec2(-1992.4, 1995.4), 0.6, Mat::FreshLeaf), (vec2(-1959.6, 2014.4), 0.8, Mat::DarkLeaf), (vec2(-1962.6, 2016.4), 0.8, Mat::DarkLeaf), (vec2(-1965.6, 2018.6), 0.8, Mat::DarkLeaf),
    (vec2(-1968.6, 2020.6), 0.8, Mat::DarkLeaf), (vec2(-2068.0, 2090.0), 1.1, Mat::DarkLeaf), (vec2(-2060.6, 2085.4), 0.9, Mat::DarkLeaf), (vec2(-2047.4, 2073.0), 0.9, Mat::DarkLeaf), (vec2(-1925.6, 2051.8), 0.45, Mat::FreshLeaf),
    (vec2(-1922.2, 2049.6), 0.45, Mat::FreshLeaf), (vec2(-1948.4, 1977.8), 1.2, Mat::DarkLeaf),
];

/// The playground: the posts of the tower with the slides, and those of the swings.
const TOWER: [f32; 4] = [-1998.4, 1929.4, -1996.4, 1931.4];
/// The bins in their yard.
const BINS: [Vec2; 2] = [vec2(-2014.0, 1913.6), vec2(-2010.6, 1917.6)];

fn shelter_posts() -> [[f32; 2]; 4] {
    [
        [0.5, 0.5],
        [SPAN - 0.5, 0.5],
        [SPAN - 0.5, SPAN - 0.5],
        [0.5, SPAN - 0.5],
    ]
}

fn bin(p: Vec2) -> Vec<[f32; 2]> {
    let along = Vec2::from_angle(0.95);
    Model::band(p - along * 0.95, p + along * 0.95, 1.7)
}

/// Where the steps go up to the terraces: along `u` at the front and at the back of the west one, and along `u` at the east one.
const WAYS: [[f32; 2]; 3] = [[24.6, 27.2], [21.6, 24.0], [71.6, 74.2]];

type Edge = ([f32; 4], &'static LazyLock<Site>, f32);

fn edges() -> Vec<Edge> {
    let y = school::TERRACE[0] - 0.01;
    let [[u0, v0, u1, _], [_, _, _, v2], [.., v3]] = WEST_TERRACE;
    let g = &gym::SITE;
    vec![
        ([u0, v0, WAYS[0][0], v0 + 0.25], g, y),
        ([WAYS[0][1], v0, u1, v0 + 0.25], g, y),
        ([u0, v0, u0 + 0.25, v3], g, y),
        ([u0, v3 - 0.25, -0.06, v3], g, y),
        ([WIDE_GYM, v2 - 0.25, WAYS[1][0], v2], g, y),
        ([WAYS[1][1], v2 - 0.25, u1, v2], g, y),
    ]
}

/// The parapet with its trefoils round the east terrace.
fn parapet() -> [[f32; 4]; 5] {
    let [u0, v0, u1, v1] = EAST_TERRACE;
    [
        [u0, v0, WAYS[2][0], v0 + 0.25],
        [WAYS[2][1], v0, u1, v0 + 0.25],
        [u1 - 0.25, v0, u1, v1],
        [u0, v1 - 0.25, u1, v1],
        [u0, 19.72, u0 + 0.25, v1 - 0.25],
    ]
}

pub fn build(m: &mut Model) {
    for (plan, y) in terraces() {
        m.floor(plan, y, 0.25, Mat::Concrete, Mat::Concrete);
    }
    let up = |m: &mut Model, site: &Site, u: [f32; 2], [a, b]: [f32; 2], y: f32| {
        let (foot, head) = (site.at((u[0] + u[1]) / 2.0, a), site.at((u[0] + u[1]) / 2.0, b));
        outdoors::steps(m, foot, head, u[1] - u[0] - 0.06, [map::ground(foot), y], Mat::Concrete);
    };
    up(m, &gym::SITE, WAYS[0], [-13.4, -11.55], school::TERRACE[0]);
    up(m, &gym::SITE, WAYS[1], [8.3, 6.55], school::TERRACE[0]);
    up(m, &school::SITE, WAYS[2], [-2.4, -0.25], school::TERRACE[1]);
    // Low walls beside those steps.
    for (site, [a, b], v, y) in [
        (&gym::SITE, WAYS[0], [-13.4, -11.62], school::TERRACE[0]),
        (&gym::SITE, WAYS[1], [6.62, 8.3], school::TERRACE[0]),
        (&school::SITE, WAYS[2], [-2.4, -0.33], school::TERRACE[1]),
    ] {
        for u in [a - 0.1, b - 0.06] {
            m.show(Mat::Concrete, area(site, [u, v[0], u + 0.16, v[1]]), 45.6, y + 0.1);
        }
    }
    // The two flights down the bank to the drive beside the wing.
    for v in BANK_STEPS {
        let (foot, head) = (junior::SITE.at(-3.3, v), junior::SITE.at(-9.0, v));
        outdoors::steps(
            m,
            foot,
            head,
            1.7,
            [map::ground(foot), map::ground(head) + 0.02],
            Mat::Concrete,
        );
    }
    for p in LAMPS {
        m.light(p, map::ground(p) + 3.9, 45_000.0, 14.0);
    }
    let y = map::ground(SIGN);
    let along = vec2(1.25, -0.9).normalize();
    for side in [1.0f32, -1.0] {
        m.sign(
            "A.L. Miller Village",
            Mat::Navy,
            SIGN + along.perp() * side * 0.11,
            y + 0.9,
            along.perp() * side,
            0.017,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (p, size, leaf) in SHRUBS {
        shrub(s, p, size, leaf);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Navy);
    }
    for p in LAMPS {
        let y = map::ground(p);
        drum(s, BLACK, p.to_array(), (y - 0.2, 0.13), (y + 0.4, 0.08), 10, 0.0);
        drum(s, BLACK, p.to_array(), (y + 0.4, 0.055), (y + 3.7, 0.045), 10, 0.0);
        drum(
            s,
            M(Mat::LampWarm),
            p.to_array(),
            (y + 3.7, 0.13),
            (y + 4.1, 0.2),
            10,
            0.0,
        );
        drum(s, BLACK, p.to_array(), (y + 4.1, 0.24), (y + 4.28, 0.05), 10, 0.0);
    }
    // The faces of the terraces, and the wall of the bank.
    let grey = C(0x9a978d);
    for (r, site, top) in edges() {
        let r = [r[0] - 0.015, r[1] - 0.015, r[2] + 0.015, r[3] + 0.015];
        cube_on(s, site, grey, r, [45.6, top - 0.05]);
        cube_on(
            s,
            site,
            WORN,
            [r[0] - 0.01, r[1] - 0.01, r[2] + 0.01, r[3] + 0.01],
            [top - 0.05, top + 0.13],
        );
    }
    for part in BANK {
        let top = bank_top(part);
        cube_on(
            s,
            &junior::SITE,
            C(0x7a4032),
            [BANK_U[0], part[0], BANK_U[1], part[1]],
            [45.8, top - 0.08],
        );
        cube_on(
            s,
            &junior::SITE,
            WORN,
            [BANK_U[0] - 0.04, part[0] - 0.04, BANK_U[1] + 0.04, part[1] + 0.04],
            [top - 0.08, top],
        );
    }
    let y = school::TERRACE[1];
    for [u0, v0, u1, v1] in parapet() {
        cube_on(
            s,
            &school::SITE,
            grey,
            [u0 - 0.015, v0 - 0.015, u1 + 0.015, v1 + 0.015],
            [45.4, y + 0.14],
        );
        cube_on(
            s,
            &school::SITE,
            WORN,
            [u0 - 0.04, v0 - 0.04, u1 + 0.04, v1 + 0.04],
            [y + 0.83, y + 0.95],
        );
        // Between them, posts with rings of three.
        let deep = v1 - v0 > u1 - u0;
        let long = if deep { v1 - v0 } else { u1 - u0 };
        let count = (long / 0.8).round().max(1.0) as usize;
        for i in 0..=count {
            let t = 0.09 + (long - 0.18) * i as f32 / count as f32;
            let r = if deep {
                [u0 + 0.05, v0 + t - 0.08, u1 - 0.05, v0 + t + 0.08]
            } else {
                [u0 + t - 0.08, v0 + 0.05, u0 + t + 0.08, v1 - 0.05]
            };
            cube_on(s, &school::SITE, STONE, r, [y + 0.14, y + 0.83]);
            if i < count {
                let mid = t + (long - 0.18) / count as f32 / 2.0;
                let (f, u) = if deep {
                    (school::SITE.right((u0 + u1) / 2.0), v0 + mid)
                } else {
                    (school::SITE.facing((v0 + v1) / 2.0), u0 + mid)
                };
                for (x, h) in [(-0.11, 0.36), (0.11, 0.36), (0.0, 0.58)] {
                    ring(s, STONE, f, [u + x, y + h], 0.09, 0.15, [-0.05, 0.05]);
                }
            }
        }
    }
    shelter(s);
    playground(s);
    // The round table on its pad, under a small roof.
    let y = map::ground(PAD);
    drum(
        s,
        C(0x8f8a7e),
        PAD.to_array(),
        (y - 0.1, 0.14),
        (y + 0.72, 0.14),
        10,
        0.0,
    );
    drum(
        s,
        C(0xa9a498),
        PAD.to_array(),
        (y + 0.72, 0.85),
        (y + 0.79, 0.85),
        16,
        0.0,
    );
    // The bins behind their fence.
    outdoors::fence(s, &YARD, 1.8, (0.15, 0.13), Mat::Bark);
    for p in BINS {
        let y = map::ground(p);
        mass_of(s, C(0x2f5a3a), &bin(p), [y, y + 1.25]);
        mass_of(
            s,
            C(0x25282a),
            &Model::band(p - Vec2::from_angle(0.95) * 1.0, p + Vec2::from_angle(0.95) * 1.0, 1.8),
            [y + 1.25, y + 1.33],
        );
    }
    // The sign: brick with a pale board.
    let y = map::ground(SIGN);
    let along = vec2(1.25, -0.9);
    mass_of(
        s,
        BRICK,
        &Model::band(SIGN - along, SIGN + along, 0.36),
        [y - 0.3, y + 0.5],
    );
    mass_of(
        s,
        WHITE,
        &Model::band(SIGN - along * 0.92, SIGN + along * 0.92, 0.2),
        [y + 0.5, y + 1.35],
    );
}

fn mass_of(s: &mut Scene, paint: Ink, plan: &[[f32; 2]], [low, high]: [f32; 2]) {
    ink(s, paint, |b| mass(b, &wound(plan.to_vec()), low, high));
}

/// A low roof on four posts, with a table under it.
fn shelter(s: &mut Scene) {
    let y = map::ground(SHELTER.at(SPAN / 2.0, SPAN / 2.0));
    for [u, v] in shelter_posts() {
        cube_on(
            s,
            &SHELTER,
            C(0x6b5a48),
            [u - 0.09, v - 0.09, u + 0.09, v + 0.09],
            [y - 0.4, y + 2.6],
        );
    }
    SHELTER.hip(
        s,
        C(0x3f4347),
        [-0.4, -0.4, SPAN + 0.4, SPAN + 0.4],
        [
            SPAN / 2.0 - 0.02,
            SPAN / 2.0 - 0.02,
            SPAN / 2.0 + 0.02,
            SPAN / 2.0 + 0.02,
        ],
        [y + 2.72, y + 4.4],
    );
    for r in [
        [-0.4, -0.4, SPAN + 0.4, -0.25],
        [-0.4, SPAN + 0.25, SPAN + 0.4, SPAN + 0.4],
        [-0.4, -0.25, -0.25, SPAN + 0.25],
        [SPAN + 0.25, -0.25, SPAN + 0.4, SPAN + 0.25],
    ] {
        cube_on(s, &SHELTER, C(0x6b5a48), r, [y + 2.55, y + 2.72]);
    }
    SHELTER.level(
        s,
        C(0x8d7b63),
        &[
            [-0.3, -0.3],
            [SPAN + 0.3, -0.3],
            [SPAN + 0.3, SPAN + 0.3],
            [-0.3, SPAN + 0.3],
        ],
        y + 2.6,
        false,
    );
    let wood = C(0x7d6248);
    cube_on(s, &SHELTER, wood, [2.55, 3.1, 4.45, 3.9], [y + 0.72, y + 0.77]);
    for v in [[2.72, 3.0], [4.0, 4.28]] {
        cube_on(s, &SHELTER, wood, [2.55, v[0], 4.45, v[1]], [y + 0.42, y + 0.46]);
    }
    for u in [2.8, 4.1] {
        cube_on(s, &SHELTER, wood, [u, 2.76, u + 0.08, 4.24], [y + 0.34, y + 0.42]);
        cube_on(s, &SHELTER, wood, [u, 3.42, u + 0.08, 3.58], [y - 0.1, y + 0.72]);
    }
}

/// A tower with a roof and two slides.
fn playground(s: &mut Scene) {
    let [x0, z0, x1, z1] = TOWER;
    let y = map::ground(vec2(x0, z0));
    let (blue, sand) = (C(0x2d4d7c), C(0xc6b48c));
    for x in [x0, x1] {
        for z in [z0, z1] {
            cube(s, blue, [x - 0.06, x + 0.06], [y - 0.3, y + 3.0], [z - 0.06, z + 0.06]);
        }
    }
    cube(s, sand, [x0, x1], [y + 1.3, y + 1.38], [z0, z1]);
    for z in [z0, z1 - 0.04] {
        cube(s, sand, [x0 + 0.06, x1 - 0.06], [y + 1.5, y + 2.1], [z, z + 0.04]);
    }
    let top = Vec3::new((x0 + x1) / 2.0, y + 3.9, (z0 + z1) / 2.0);
    let c = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
        .map(|[x, z]| Vec3::new(x + (x - top.x).signum() * 0.2, y + 3.0, z + (z - top.z).signum() * 0.2));
    for i in 0..4 {
        sheet3(s, blue, &[c[i], c[(i + 1) % 4], top], top + Vec3::Y * 90.0);
    }
    for x in [x0 - 0.4, x1 + 0.4] {
        beam(
            s,
            sand,
            Vec3::new(x, y + 1.32, z1 - 0.1),
            Vec3::new(x, y + 0.25, z1 + 2.5),
            [0.55, 0.06],
        );
        for side in [-0.28, 0.28] {
            beam(
                s,
                sand,
                Vec3::new(x + side, y + 1.44, z1 - 0.1),
                Vec3::new(x + side, y + 0.37, z1 + 2.5),
                [0.05, 0.2],
            );
        }
    }
}
