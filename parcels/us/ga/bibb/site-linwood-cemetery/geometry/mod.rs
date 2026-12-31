//! Linwood Cemetery, 120 Pursley Street: the burial ground of Pleasant Hill, laid out in 1894 with curving drives on two hills with a creek
//! between them. Two parts are kept clear, one by Walnut Street and one round the loop at the end of Pursley Street. Woods have grown over
//! the rest. On the bluff over the interstate stands the memorial for Sergeant Rodney M. Davis.
//!
//! The stones and trees are in `data/linwood-cemetery.bin`, as `graves` reads them. Heights are above the lab's floor. Sources are in
//! `docs/research/linwood-cemetery.md`.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            graves,
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Linwood Cemetery, 120 Pursley Street",
    evidence: &[
        Evidence {
            what: "The places, sizes and tones of the stones in the two cleared parts, the kerbs and walls round lots, the loop of gravel, the paved lot by Walnut Street and the plan of the memorial",
            known: Known::Measured,
            from: "The county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The ground with its creek, and the trees with their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018, flown to February 2020",
        },
        Evidence {
            what: "The memorial for Sergeant Davis on the bluff: 3-tier stepped polished grey-granite base, grey portrait die, jet-black obelisk with battlefield cross etched on the shaft, black iron picket perimeter fence, three granite slab benches and two ground uplights",
            known: Known::Seen,
            from: "Ground-level photos of December 2025 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The heights of the kerbs, which are of brick, and the shapes of the stones by their outline",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What lies under the woods between the two parts, where more graves are",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1960.0, -140.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        all_stones().for_each(|stone| stone.draw(s));
        for &(line, look, top) in KERBS {
            let ink = match look {
                Look::Brick => [C(0x7c4335), C(0x86503f)],
                Look::Pale => [C(0xa09c90), C(0xaeaa9e)],
                Look::Dark => [C(0x6f6d67), C(0x7a7871)],
            };
            for w in line.windows(2) {
                graves::level_wall(s, ink, w[0].into(), w[1].into(), 0.22, top);
            }
        }
        draw_memorial(s);
        bar(s);
    },
    ground: paint,
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let site = memorial();
    let y = map::ground(site.at(0.0, 0.0)) + 0.90;
    m.sign(
        "Davis",
        Mat::Charcoal,
        site.at(0.0, -0.71),
        y,
        site.facing(0.0).out.xz(),
        0.02,
    );
    m
});

/// The corner that the table counts from, and how many stones and trees it has.
const CORNER: Vec2 = Vec2::new(-2129.0, -340.0);
const STONES: usize = 602;
const TREE_COUNT: usize = 2085;
static BYTES: &[u8; STONES * graves::STONE + TREE_COUNT * graves::TREE] = include_bytes!("linwood-cemetery.bin");

fn all_stones() -> impl Iterator<Item = graves::Stone> {
    graves::stones(BYTES, CORNER, STONES)
}

#[derive(Clone, Copy)]
enum Look {
    Brick,
    Pale,
    Dark,
}
use Look::*;

/// Kerbs and low walls round lots: their line, what they are of and their top over the ground.
const KERBS: &[(&[[f32; 2]], Look, f32)] = &[
    // By Walnut Street.
    (
        &[
            [-2067.5, -43.5],
            [-2062.5, -45.8],
            [-2060.8, -42.8],
            [-2067.3, -38.3],
            [-2067.5, -43.5],
        ],
        Pale,
        0.22,
    ),
    (
        &[
            [-2065.1, -48.8],
            [-2061.2, -51.5],
            [-2059.0, -48.3],
            [-2063.3, -45.4],
            [-2065.1, -48.8],
        ],
        Pale,
        0.2,
    ),
    (
        &[[-2060.0, -50.6], [-2058.5, -52.1], [-2057.0, -50.2], [-2059.3, -48.3]],
        Brick,
        0.14,
    ),
    (&[[-2059.1, -48.2], [-2058.4, -45.6], [-2061.5, -43.9]], Pale, 0.14),
    (&[[-2050.8, -45.0], [-2046.7, -39.2]], Brick, 0.1),
    (
        &[
            [-2074.1, 16.5],
            [-2073.5, 15.2],
            [-2071.0, 13.4],
            [-2069.2, 16.2],
            [-2073.9, 19.2],
            [-2074.1, 16.5],
        ],
        Brick,
        0.18,
    ),
    (
        &[
            [-2071.2, 10.2],
            [-2069.0, 8.1],
            [-2065.2, 13.1],
            [-2067.2, 14.7],
            [-2069.5, 11.5],
        ],
        Pale,
        0.14,
    ),
    (
        &[
            [-2061.2, 1.5],
            [-2057.8, -0.2],
            [-2053.8, 5.6],
            [-2057.0, 7.8],
            [-2061.2, 1.5],
        ],
        Dark,
        0.12,
    ),
    (
        &[
            [-2055.0, -0.9],
            [-2053.2, -2.7],
            [-2051.3, -0.2],
            [-2053.2, 1.3],
            [-2055.0, -0.9],
        ],
        Brick,
        0.16,
    ),
    (
        &[
            [-2057.8, -4.4],
            [-2056.2, -6.0],
            [-2055.4, -5.3],
            [-2057.0, -3.9],
            [-2057.8, -4.4],
        ],
        Pale,
        0.16,
    ),
    (
        &[
            [-2089.8, 25.6],
            [-2086.9, 23.4],
            [-2084.9, 26.1],
            [-2087.7, 28.1],
            [-2089.8, 25.6],
        ],
        Brick,
        0.2,
    ),
    (
        &[
            [-2092.2, 35.6],
            [-2092.7, 33.1],
            [-2089.4, 30.0],
            [-2086.2, 33.3],
            [-2090.1, 36.0],
        ],
        Pale,
        0.12,
    ),
    (
        &[
            [-2077.7, 29.7],
            [-2074.9, 25.0],
            [-2073.0, 27.8],
            [-2077.0, 31.0],
            [-2077.7, 29.7],
        ],
        Pale,
        0.14,
    ),
    (
        &[[-2066.2, 28.1], [-2074.7, 34.0], [-2073.0, 36.6], [-2069.2, 34.0]],
        Pale,
        0.17,
    ),
    (&[[-2068.5, 33.3], [-2066.8, 32.0]], Pale, 0.14),
    (&[[-2066.2, 28.1], [-2062.5, 25.3], [-2061.2, 27.5]], Pale, 0.12),
    (
        &[
            [-2050.9, 25.5],
            [-2048.3, 24.4],
            [-2047.6, 26.6],
            [-2050.1, 27.7],
            [-2050.9, 25.5],
        ],
        Dark,
        0.2,
    ),
    (
        &[
            [-2047.4, 25.8],
            [-2045.0, 24.3],
            [-2041.9, 31.2],
            [-2044.7, 32.3],
            [-2047.4, 25.8],
        ],
        Dark,
        0.12,
    ),
    (&[[-2069.4, 0.6], [-2063.8, -0.6], [-2065.0, -3.8]], Pale, 0.1),
    // Round the loop.
    (
        &[
            [-1917.5, -240.2],
            [-1913.7, -243.0],
            [-1911.5, -240.0],
            [-1915.5, -237.2],
            [-1917.5, -240.2],
        ],
        Pale,
        0.18,
    ),
    (
        &[
            [-1924.8, -242.8],
            [-1921.5, -245.2],
            [-1920.0, -243.0],
            [-1923.2, -241.0],
            [-1924.8, -242.8],
        ],
        Pale,
        0.14,
    ),
    (&[[-1955.5, -240.3], [-1951.6, -243.0], [-1948.8, -239.2]], Pale, 0.12),
    (
        &[
            [-1911.1, -222.3],
            [-1907.2, -225.2],
            [-1905.3, -222.4],
            [-1909.2, -219.5],
            [-1911.1, -222.3],
        ],
        Pale,
        0.33,
    ),
    (
        &[
            [-1888.7, -228.2],
            [-1884.2, -230.9],
            [-1882.2, -228.1],
            [-1886.5, -225.2],
            [-1888.7, -228.2],
        ],
        Pale,
        0.26,
    ),
    (
        &[
            [-1884.5, -238.0],
            [-1882.2, -233.8],
            [-1883.9, -231.9],
            [-1886.9, -236.5],
        ],
        Pale,
        0.12,
    ),
    (&[[-1896.1, -233.6], [-1895.3, -228.9], [-1895.2, -225.0]], Dark, 0.3),
    (&[[-1885.6, -224.3], [-1884.5, -221.9], [-1880.8, -225.0]], Pale, 0.12),
    (&[[-1863.4, -227.9], [-1861.6, -225.0], [-1865.3, -222.1]], Brick, 0.14),
    (
        &[
            [-1916.7, -213.4],
            [-1912.9, -216.2],
            [-1910.9, -213.6],
            [-1914.9, -210.9],
            [-1916.7, -213.4],
        ],
        Pale,
        0.12,
    ),
    (
        &[
            [-1910.7, -213.7],
            [-1907.3, -216.5],
            [-1905.3, -214.0],
            [-1909.0, -210.7],
            [-1910.7, -213.7],
        ],
        Pale,
        0.2,
    ),
    (
        &[
            [-1902.5, -210.6],
            [-1898.5, -213.4],
            [-1896.9, -211.0],
            [-1901.0, -207.8],
            [-1902.5, -210.6],
        ],
        Pale,
        0.26,
    ),
    (
        &[
            [-1892.3, -213.3],
            [-1888.6, -215.7],
            [-1886.6, -212.9],
            [-1890.3, -210.4],
            [-1892.3, -213.3],
        ],
        Pale,
        0.12,
    ),
    (
        &[
            [-1869.2, -208.3],
            [-1864.2, -211.8],
            [-1861.6, -207.8],
            [-1866.7, -204.8],
            [-1869.2, -208.3],
        ],
        Pale,
        0.14,
    ),
    (
        &[
            [-1877.0, -183.3],
            [-1873.2, -186.2],
            [-1871.3, -183.6],
            [-1875.2, -181.0],
            [-1877.0, -183.3],
        ],
        Dark,
        0.42,
    ),
    (
        &[
            [-1898.3, -187.3],
            [-1894.8, -189.8],
            [-1892.2, -186.6],
            [-1895.8, -184.1],
            [-1898.3, -187.3],
        ],
        Pale,
        0.12,
    ),
    (
        &[
            [-1896.9, -165.0],
            [-1893.5, -167.5],
            [-1889.8, -162.2],
            [-1893.2, -159.0],
            [-1896.9, -165.0],
        ],
        Brick,
        0.2,
    ),
    (
        &[
            [-1902.9, -138.2],
            [-1895.6, -142.2],
            [-1894.0, -139.0],
            [-1901.2, -136.0],
            [-1902.9, -138.2],
        ],
        Brick,
        0.18,
    ),
    (
        &[
            [-1929.8, -160.5],
            [-1926.0, -163.4],
            [-1924.2, -160.2],
            [-1927.7, -157.8],
            [-1929.8, -160.5],
        ],
        Pale,
        0.14,
    ),
    (
        &[
            [-1924.9, -154.3],
            [-1916.9, -159.9],
            [-1915.9, -156.7],
            [-1923.5, -151.8],
            [-1924.9, -154.3],
        ],
        Pale,
        0.18,
    ),
    (
        &[
            [-1924.0, -148.8],
            [-1917.9, -153.0],
            [-1915.7, -149.0],
            [-1921.6, -145.1],
            [-1924.0, -148.8],
        ],
        Brick,
        0.18,
    ),
    (&[[-1927.0, -144.0], [-1919.5, -134.0]], Pale, 0.1),
    (
        &[
            [-1921.0, -139.3],
            [-1917.7, -142.3],
            [-1916.0, -139.2],
            [-1919.0, -137.5],
            [-1921.0, -139.3],
        ],
        Pale,
        0.12,
    ),
    (
        &[
            [-1922.9, -169.0],
            [-1921.2, -171.0],
            [-1918.6, -169.2],
            [-1921.3, -166.4],
            [-1922.9, -169.0],
        ],
        Brick,
        0.18,
    ),
    (
        &[
            [-1944.5, -176.5],
            [-1942.5, -179.0],
            [-1936.2, -173.2],
            [-1940.0, -170.5],
            [-1944.5, -176.5],
        ],
        Brick,
        0.24,
    ),
    (&[[-1938.9, -216.7], [-1934.7, -219.3], [-1932.5, -216.0]], Pale, 0.14),
    (
        &[
            [-1940.5, -210.6],
            [-1936.0, -213.8],
            [-1932.5, -209.5],
            [-1938.7, -207.7],
            [-1940.5, -210.6],
        ],
        Pale,
        0.14,
    ),
    (
        &[
            [-1931.7, -223.8],
            [-1928.0, -226.5],
            [-1924.8, -221.8],
            [-1928.8, -219.3],
            [-1931.7, -223.8],
        ],
        Brick,
        0.14,
    ),
    (&[[-1888.5, -198.3], [-1885.9, -195.5]], Pale, 0.24),
];

/// The loop of gravel in the eastern part, from its western arm round to the end of the asphalt. Under the trees of its north-west and
/// south-west it is drawn on as the plan of 1927 has it.
const LOOP: [[f32; 2]; 25] = [
    [-1972.0, -232.0],
    [-1972.0, -236.0],
    [-1970.5, -246.0],
    [-1967.5, -252.0],
    [-1963.0, -258.0],
    [-1955.0, -265.0],
    [-1946.0, -270.0],
    [-1938.0, -272.5],
    [-1932.0, -273.5],
    [-1925.0, -272.5],
    [-1919.0, -269.5],
    [-1912.0, -264.0],
    [-1904.0, -255.0],
    [-1898.0, -246.0],
    [-1894.5, -236.0],
    [-1893.0, -225.0],
    [-1893.7, -216.0],
    [-1896.5, -209.0],
    [-1902.0, -202.0],
    [-1910.0, -195.0],
    [-1922.0, -186.0],
    [-1929.0, -177.0],
    [-1932.0, -168.0],
    [-1933.0, -155.0],
    [-1932.6, -143.0],
];
/// The paved lot by Walnut Street and the apron of concrete that leads to it, and the end of the old drive.
const PAVED: [[f32; 2]; 4] = [[-2057.8, 30.5], [-2051.1, 27.0], [-2048.0, 36.4], [-2053.8, 39.1]];
const OLD_DRIVE: [[f32; 2]; 3] = [[-2088.0, 44.0], [-2089.0, 47.0], [-2091.5, 52.0]];

/// The memorial's obelisk, which looks down the plaza to the south-west.
fn memorial() -> Site {
    Site::new(-1850.3, -226.2, 57.0)
}
const PLAZA: [[f32; 2]; 5] = [
    [-1849.8, -229.5],
    [-1847.1, -225.6],
    [-1852.6, -221.0],
    [-1856.3, -221.3],
    [-1857.6, -225.6],
];
/// The low wall of concrete on the side of the bluff.
const BLUFF: [[f32; 2]; 2] = [[-1849.1, -229.6], [-1846.8, -225.9]];
/// Its ends, and the heights of its foot and its level top, which is a guess.
fn bluff() -> ([Vec2; 2], f32, f32) {
    let ends = BLUFF.map(Vec2::from);
    let sides = (ends[1] - ends[0]).normalize().perp() * 0.7;
    let around: Vec<f32> = [0.0, 0.25, 0.5, 0.75, 1.0]
        .iter()
        .flat_map(|&t| [-1.0, 1.0].map(|k| map::ground(ends[0].lerp(ends[1], t) + sides * k)))
        .collect();
    (
        ends,
        around.iter().copied().fold(f32::MAX, f32::min) - 0.3,
        around.iter().copied().fold(f32::MIN, f32::max) + 0.55,
    )
}
/// Three symmetrical polished grey-granite slab benches in U-formation around the obelisk (IMG_1535):
/// `(u, v, half_u, half_v)` in `memorial()` local coordinates.
const MEMORIAL_BENCHES: [([f32; 2], [f32; 2]); 3] = [
    ([-2.35, -2.25], [0.34, 0.88]),
    ([2.35, -2.25], [0.34, 0.88]),
    ([0.0, -4.05], [0.92, 0.36]),
];

fn paint(s: &mut Scene, tile: IVec2) {
    // Two tracks of wheels with grass and leaves between them.
    let line = LOOP.map(Vec2::from);
    s.lay_path(tile, Mat::Dirt, &line, 3.0, 2);
    for side in [-0.75, 0.75] {
        let track: Vec<Vec2> = (0..line.len())
            .map(|i| {
                let way = (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalize();
                line[i] + way.perp() * side
            })
            .collect();
        s.lay_path(tile, Mat::Cobble, &track, 0.6, 3);
    }
    s.lay(tile, Mat::Asphalt, &wound(PAVED.to_vec()), 4);
    s.lay_path(tile, Mat::Asphalt, &OLD_DRIVE.map(Vec2::from), 3.0, 4);
    s.lay(tile, Mat::Concrete, &outdoors::round(vec2(-2079.5, 46.5), 2.4, 20), 3);
    s.lay(tile, Mat::Concrete, &wound(PLAZA.to_vec()), 4);
}

fn draw_memorial(s: &mut Scene) {
    const BLACK: Ink = C(0x181a1e);
    const ETCH: Ink = C(0x6b7078);
    const DARK_GREY: Ink = C(0x6e7174);
    const MID_GREY: Ink = C(0x8c9095);
    const POLISHED: Ink = C(0xa8acb1);
    let site = memorial();
    let y = map::ground(site.at(0.0, 0.0));

    // Three-tier stepped polished grey-granite pedestal & wide bench-height apron slab (IMG_1535).
    site.cuboid(s, DARK_GREY, [-0.95, 0.95], [y - 0.4, y + 0.36], [-0.88, 0.88]);
    site.cuboid(s, POLISHED, [-1.34, 1.34], [y + 0.36, y + 0.48], [-1.14, 1.14]);
    site.cuboid(s, MID_GREY, [-1.02, 1.02], [y + 0.48, y + 0.76], [-0.86, 0.86]);
    site.cuboid(s, MID_GREY, [-0.78, 0.78], [y + 0.76, y + 1.02], [-0.68, 0.68]);
    // Tall polished grey portrait die block with etched portrait silhouette on the plaza (-v) face.
    site.cuboid(s, MID_GREY, [-0.56, 0.56], [y + 1.02, y + 1.90], [-0.50, 0.50]);
    for (u, v) in [
        ([-0.15, 0.15], [1.66, 1.84]),
        ([-0.12, 0.12], [1.50, 1.66]),
        ([-0.26, 0.26], [1.22, 1.50]),
    ] {
        site.cuboid(s, DARK_GREY, u, v.map(|h| y + h), [-0.512, -0.496]);
    }

    // Jet-black polished granite obelisk rising to ~4.35 m (14 ft) with battlefield cross etched on the shaft.
    let p = site.at(0.0, 0.0);
    let turn = 57.0_f32.to_radians() + std::f32::consts::FRAC_PI_4;
    let r = std::f32::consts::SQRT_2;
    drum(s, BLACK, [p.x, p.y], (y + 1.90, 0.36 * r), (y + 3.88, 0.24 * r), 4, turn);
    drum(s, BLACK, [p.x, p.y], (y + 3.88, 0.24 * r), (y + 4.35, 0.0), 4, turn);
    for (u, v) in [
        // Inverted rifle barrel/stock, helmet crown, and combat boots etched on the front (-v) obelisk face.
        ([-0.025, 0.025], [2.22, 3.22]),
        ([-0.14, 0.14], [3.20, 3.32]),
        ([-0.10, 0.10], [3.32, 3.42]),
        ([-0.16, -0.04], [2.12, 2.34]),
        ([0.04, 0.16], [2.12, 2.34]),
    ] {
        let mid_h: f32 = (v[0] + v[1]) * 0.5;
        let face_v = -(0.36 - 0.12 * ((mid_h - 1.90) / 1.98).clamp(0.0, 1.0));
        site.cuboid(s, ETCH, u, v.map(|h| y + h), [face_v - 0.015, face_v + 0.005]);
    }

    // Two circular flush ground uplights recessed into the concrete plaza flanking the obelisk.
    for u in [-1.62_f32, 1.62] {
        let lp = site.at(u, -0.35);
        let ly = map::ground(lp);
        drum(s, DARK_GREY, [lp.x, lp.y], (ly - 0.05, 0.15), (ly + 0.025, 0.15), 12, 0.0);
        drum(s, POLISHED, [lp.x, lp.y], (ly + 0.025, 0.10), (ly + 0.032, 0.10), 12, 0.0);
    }

    // Black wrought-iron picket perimeter fence enclosing the overlook plaza on three sides (IMG_1535).
    let perimeter: Vec<Vec2> = [
        [-3.25, -4.35],
        [-3.25, 1.85],
        [3.25, 1.85],
        [3.25, -4.35],
    ]
    .into_iter()
    .map(|[u, v]| site.at(u, v))
    .collect();
    outdoors::fence(s, &perimeter, 1.15, (0.13, 0.022), Mat::Metal);

    // The low wall of concrete behind it, above the bluff.
    let ([a, b], low, high) = bluff();
    let (middle, along) = ((a + b) / 2.0, (b - a).normalize().extend(0.0).xzy());
    block(
        s,
        C(0xa9a598),
        middle.extend((low + high - 0.08) / 2.0).xzy(),
        along,
        Vec3::new(a.distance(b), high - 0.08 - low, 1.1),
    );
    block(
        s,
        C(0xb5b1a4),
        middle.extend(high - 0.04).xzy(),
        along,
        Vec3::new(a.distance(b), 0.08, 1.2),
    );

    // Three symmetrical polished grey-granite slab benches on wide central pedestals (IMG_1535).
    for ([bu, bv], [hu, hv]) in MEMORIAL_BENCHES {
        let bp = site.at(bu, bv);
        let by = map::ground(bp);
        site.cuboid(s, POLISHED, [bu - hu, bu + hu], [by + 0.36, by + 0.48], [bv - hv, bv + hv]);
        site.cuboid(
            s,
            DARK_GREY,
            [bu - hu * 0.68, bu + hu * 0.68],
            [by - 0.25, by + 0.36],
            [bv - hv * 0.62, bv + hv * 0.62],
        );
    }
}

/// The bar across the old drive.
fn bar(s: &mut Scene) {
    let [a, b] = [vec2(-2090.6, 43.4), vec2(-2085.8, 44.9)].map(|p| outdoors::up(p, 0.0));
    let steel = C(0x3c3a36);
    for p in [a, b] {
        drum(s, steel, [p.x, p.z], (p.y - 0.3, 0.06), (p.y + 0.95, 0.06), 8, 0.0);
    }
    super::ellamae_league_house::beam(s, steel, a + Vec3::Y * 0.8, b + Vec3::Y * 0.8, [0.05, 0.07]);
}
