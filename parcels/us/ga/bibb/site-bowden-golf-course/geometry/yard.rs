//! What stands round the clubhouse: the cart shed with its carts, the pavilion, the car park, the beds, the practice tee, and the shed and
//! the shop of those who keep the course.

use super::*;
use crate::batch::contains;

/// The long shed for the carts, from the south end of its open side: `u` goes north along it and `v` in to the west.
static SHED: LazyLock<Site> = LazyLock::new(|| Site::new(2850.4, -5365.3, -77.3));
const SHED_ROOF: [f32; 4] = [0.0, 0.0, 38.2, 11.9];
const SHED_EAVES: f32 = 41.95;
const SHED_RIDGE: f32 = 42.45;
/// The pavilion, from the north-east corner of its roof.
static PAVILION: LazyLock<Site> = LazyLock::new(|| Site::new(2876.0, -5399.5, 187.0));
const PAVILION_ROOF: [f32; 4] = [0.0, 0.0, 3.85, 6.1];
/// The long shed of the yard, from the south end of its side to the yard, with a part under a grey roof beyond `SPLIT`.
static BARN: LazyLock<Site> = LazyLock::new(|| Site::new(2988.3, -5565.0, -51.2));
const BARN_LONG: f32 = 37.2;
const SPLIT: f32 = 19.0;
/// The large doors to the yard: the middle of each along the front, half its width and its height.
const BARN_DOORS: [(f32, f32, f32); 5] = [
    (4.0, 1.7, 3.0),
    (9.2, 1.7, 3.0),
    (23.5, 1.9, 3.1),
    (28.6, 1.9, 3.1),
    (33.7, 1.9, 3.1),
];
const LEAN: [f32; 4] = [12.0, -6.2, 18.0, 0.05];
/// The shop of concrete blocks, from the north end of its front.
static SHOP: LazyLock<Site> = LazyLock::new(|| Site::new(3028.5, -5561.5, 96.8));
/// The posts of its porch, along it.
const PORCH: [f32; 3] = [0.4, 4.8, 9.2];
const SHOP_WALLS: [f32; 4] = [0.3, 0.3, 8.1, 9.3];

const RUST: Ink = C(0x9c6f58);
const BROWN: Ink = C(0x6b3f36);
const TIN: Ink = C(0xa5a59f);
const POSTS: Ink = C(0x2c4a38);

#[rustfmt::skip]
const LOT: &[[f32; 2]] = &[[2811.0, -5486.0], [2826.0, -5496.5], [2842.0, -5505.0], [2860.0, -5507.0], [2876.0, -5505.0], [2874.2, -5495.0], [2860.4, -5417.0], [2848.0, -5417.5], [2835.0, -5421.0], [2826.0, -5435.0], [2820.0, -5447.0], [2817.0, -5460.0], [2811.0, -5474.0]];
/// The asphalt between the clubhouse, the shed and the greens.
const APRON: &[[f32; 2]] = &[
    [2852.0, -5416.0],
    [2880.0, -5411.5],
    [2892.0, -5413.0],
    [2888.5, -5406.0],
    [2888.0, -5396.0],
    [2890.5, -5391.8],
    [2906.8, -5388.2],
    [2905.8, -5380.0],
    [2908.6, -5370.0],
    [2906.0, -5352.0],
    [2898.0, -5351.0],
    [2874.0, -5355.5],
    [2858.0, -5359.6],
    [2851.0, -5363.5],
    [2859.5, -5402.5],
];
/// The grass that it goes round, with the pavilion.
const ISLAND: &[[f32; 2]] = &[
    [2864.5, -5410.2],
    [2872.0, -5409.5],
    [2880.0, -5406.8],
    [2883.3, -5401.0],
    [2883.5, -5394.0],
    [2881.5, -5388.6],
    [2876.0, -5386.0],
    [2866.0, -5388.0],
    [2862.5, -5391.0],
    [2862.0, -5398.0],
];
const TRIANGLE: &[[f32; 2]] = &[[2811.6, -5472.4], [2818.0, -5474.4], [2817.4, -5467.9]];
const BED: &[[f32; 2]] = &[
    [2882.4, -5378.0],
    [2883.4, -5379.4],
    [2886.4, -5379.3],
    [2889.0, -5377.6],
    [2891.0, -5377.2],
    [2894.0, -5378.0],
    [2896.9, -5377.0],
    [2898.1, -5374.0],
    [2897.2, -5371.0],
    [2895.0, -5371.4],
    [2895.4, -5374.7],
];
/// The asphalt and the bare ground of the yard.
const YARD: &[[f32; 2]] = &[
    [2977.0, -5571.0],
    [2979.0, -5569.5],
    [2990.0, -5563.0],
    [3000.0, -5560.0],
    [3006.0, -5553.6],
    [3027.0, -5551.0],
    [3027.0, -5547.8],
    [3006.0, -5549.0],
    [2990.0, -5552.0],
    [2981.0, -5550.0],
    [2977.0, -5545.0],
    [2973.0, -5536.0],
    [2969.5, -5536.0],
    [2975.0, -5552.0],
];
const BARE: &[[f32; 2]] = &[
    [3000.0, -5561.0],
    [3006.0, -5554.0],
    [3027.0, -5551.5],
    [3028.5, -5561.5],
    [3040.0, -5566.0],
    [3046.0, -5573.0],
    [3030.0, -5573.0],
    [3018.0, -5582.0],
    [3011.0, -5594.0],
    [3004.0, -5584.0],
    [3012.0, -5575.0],
];

/// The round shrubs, how large they are, and their leaves.
const SHRUBS: [(Vec2, f32, Mat); 22] = [
    (Vec2::new(2883.6, -5378.6), 0.75, Mat::DarkLeaf),
    (Vec2::new(2884.9, -5378.7), 0.8, Mat::RedLeaf),
    (Vec2::new(2886.6, -5378.2), 0.75, Mat::RedLeaf),
    (Vec2::new(2891.7, -5377.0), 0.8, Mat::RedLeaf),
    (Vec2::new(2893.1, -5376.9), 0.8, Mat::RedLeaf),
    (Vec2::new(2894.6, -5376.5), 0.85, Mat::DarkLeaf),
    (Vec2::new(2896.2, -5376.1), 0.85, Mat::FreshLeaf),
    (Vec2::new(2896.7, -5374.6), 0.8, Mat::FreshLeaf),
    (Vec2::new(2896.6, -5373.2), 0.75, Mat::DarkLeaf),
    (Vec2::new(2896.0, -5371.8), 0.8, Mat::FreshLeaf),
    (Vec2::new(2814.2, -5472.0), 0.7, Mat::RedLeaf),
    (Vec2::new(2816.4, -5472.8), 0.7, Mat::DarkLeaf),
    (Vec2::new(2816.5, -5470.4), 0.6, Mat::RedLeaf),
    (Vec2::new(2896.5, -5333.6), 0.9, Mat::DarkLeaf),
    (Vec2::new(2894.6, -5333.2), 0.9, Mat::DarkLeaf),
    (Vec2::new(2892.7, -5332.8), 0.9, Mat::DarkLeaf),
    (Vec2::new(2890.8, -5332.4), 0.9, Mat::DarkLeaf),
    (Vec2::new(2888.9, -5332.0), 0.9, Mat::DarkLeaf),
    (Vec2::new(2884.4, -5332.2), 1.2, Mat::RedLeaf),
    (Vec2::new(2882.4, -5332.4), 1.1, Mat::RedLeaf),
    (Vec2::new(2880.4, -5332.6), 1.0, Mat::FreshLeaf),
    (Vec2::new(2886.6, -5332.0), 1.1, Mat::FreshLeaf),
];
const HEAPS: [(Vec2, f32); 3] = [
    (Vec2::new(2866.0, -5493.6), 1.3),
    (Vec2::new(2869.7, -5486.8), 0.9),
    (Vec2::new(2867.0, -5478.0), 1.1),
];
const PATIO: [Vec2; 3] = [
    Vec2::new(2866.0, -5404.6),
    Vec2::new(2869.2, -5406.6),
    Vec2::new(2879.4, -5402.8),
];
const FLAGPOLE: Vec2 = Vec2::new(2891.8, -5438.9);
/// The tractors in the yard: place, the way each looks, and paint.
const TRACTORS: [(Vec2, Vec2, Ink); 6] = [
    (Vec2::new(2970.6, -5563.4), Vec2::new(1.0, 0.0), C(0xc4572b)),
    (Vec2::new(2970.4, -5567.6), Vec2::new(1.0, 0.3), C(0xc4572b)),
    (Vec2::new(2991.0, -5594.6), Vec2::new(0.1, 1.0), C(0x3f6b3c)),
    (Vec2::new(2984.4, -5595.6), Vec2::new(1.0, 0.1), C(0x5b7a99)),
    (Vec2::new(3020.2, -5555.4), Vec2::new(0.1, 1.0), C(0x3f7a3f)),
    (Vec2::new(3009.4, -5569.6), Vec2::new(1.0, 0.4), C(0x5b7a99)),
];
/// Runs of wire fence at the yard.
const FENCES: [&[Vec2]; 2] = [
    &[
        Vec2::new(2988.6, -5588.6),
        Vec2::new(2999.6, -5601.6),
        Vec2::new(3003.6, -5601.4),
    ],
    &[Vec2::new(3002.4, -5568.4), Vec2::new(3008.8, -5575.0)],
];

/// The carts: those in rows before the clubhouse, and those in the shed.
fn carts() -> Vec<(Vec2, Vec2)> {
    let ahead = vec2(0.98, 0.2);
    let mut all: Vec<_> = (0..12)
        .map(|i| {
            let (row, n) = ((i / 3) as f32, (i % 3) as f32);
            (
                vec2(2863.6 - 0.38 * row + 2.75 * n, -5386.8 + 1.68 * row + 0.62 * n),
                ahead,
            )
        })
        .collect();
    let out = SHED.at(0.0, 0.0) - SHED.at(0.0, 1.0);
    for i in 0..18 {
        for v in [4.3, 7.4, 10.0] {
            if !(i * 7 + v as usize * 3).is_multiple_of(5) {
                all.push((SHED.at(2.2 + 2.0 * i as f32, v), out));
            }
        }
    }
    all
}

/// Where the tables under the pavilion are along it.
const PICNIC: [f32; 2] = [1.75, 4.35];

fn shed_posts() -> impl Iterator<Item = [f32; 2]> {
    (1..8)
        .map(|i| [0.46 + 4.66 * i as f32, 0.5])
        .chain((1..4).map(|i| [0.46 + 9.32 * i as f32, 5.95]))
}
fn pavilion_posts() -> impl Iterator<Item = [f32; 2]> {
    [0.5, 3.35].into_iter().flat_map(|u| [0.6, 5.5].map(|v| [u, v]))
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    vec![
        (
            SHED.plan([0.4, 5.0, SHED_ROOF[2] - 0.4, SHED_ROOF[3] - 0.4]),
            38.5,
            SHED_RIDGE - 0.2,
        ),
        (BARN.plan([0.1, 0.1, BARN_LONG - 0.1, 8.8]), 44.0, 48.2),
        (SHOP.plan(SHOP_WALLS), 43.4, 46.9),
    ]
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    if course::owner(tile) != Some(course::CLUB) {
        return;
    }
    s.lay(tile, Mat::Dirt, BARE, 1);
    for plan in [LOT, APRON, YARD] {
        s.lay(tile, Mat::Asphalt, plan, 2);
    }
    s.lay(
        tile,
        Mat::Asphalt,
        &SHED.plan([-0.6, -1.2, SHED_ROOF[2], SHED_ROOF[3]]),
        2,
    );
    s.lay(tile, Mat::Lawn, ISLAND, 3);
    for plan in [TRIANGLE, BED] {
        s.lay(tile, Mat::Mulch, plan, 4);
    }
    s.lay(
        tile,
        Mat::Mulch,
        &[
            [2879.0, -5334.0],
            [2898.0, -5335.0],
            [2898.0, -5332.2],
            [2879.0, -5330.8],
        ],
        2,
    );
    // The lines of the car park: how far each row is from its eastern edge, and how far it goes along that.
    let from = vec2(2875.6, -5504.0);
    let along = (vec2(2860.5, -5418.5) - from).normalize();
    let west = along.perp();
    for (near, far) in [(0.4, 5.4), (14.5, 19.6), (19.6, 24.7), (34.0, 39.2), (39.2, 44.4)] {
        for i in 1..32 {
            let (a, b) = (
                from + along * 2.72 * i as f32 + west * near,
                from + along * 2.72 * i as f32 + west * far,
            );
            if [a, b].iter().all(|&p| contains(LOT, p))
                && !HEAPS
                    .iter()
                    .any(|(h, tall)| h.distance((a + b) / 2.0) < tall * 2.4 + 2.0)
            {
                s.lay(tile, Mat::WhitePaint, &Model::band(a, b, 0.1), 3);
            }
        }
    }
    for i in 0..3 {
        let p = vec2(2869.0 - 3.0 * i as f32 * 0.4, -5499.0 + 8.0 * i as f32);
        s.lay(tile, Mat::Butter, &outdoors::round(p, 5.0, 12), 3);
    }
}

pub fn build(m: &mut Model) {
    for (i, at) in PATIO.iter().enumerate() {
        let y = map::ground(*at);
        m.show(Mat::Metal, outdoors::round(*at, 0.52, 14), y + 0.7, y + 0.725);
        m.show(Mat::Metal, outdoors::round(*at, 0.03, 6), y - 0.1, y + 0.7);
        for k in 0..4 {
            let turn = Vec2::from_angle(0.5 + i as f32 + k as f32 * std::f32::consts::FRAC_PI_2);
            furniture::chair(m, *at + turn * 0.76, -turn, y, Mat::Metal, Mat::Metal);
        }
    }
    for v in [2.0, 6.0, 10.0] {
        for i in 0..3 {
            let u = 6.0 + 13.0 * i as f32;
            if v == 6.0 {
                m.light(SHED.at(u, v), SHED_EAVES - 0.25, 1600.0, 12.0);
            }
        }
    }
    m.light(
        PAVILION.at(1.92, 3.05),
        map::ground(PAVILION.at(1.92, 3.05)) + 2.6,
        1200.0,
        8.0,
    );
    let at = CLUB.at(15.0, 4.93);
    m.sign("Bowden golf course", Mat::Navy, at, 41.93, way(0.0, -1.0), 0.013);
}

pub fn draw(s: &mut Scene) {
    cart_shed(s);
    pavilion(s);
    barn(s);
    shop(s);
    for (i, (at, ahead)) in carts().into_iter().enumerate() {
        cart(
            s,
            at,
            ahead.normalize(),
            if i % 4 == 0 { C(0x2f5a42) } else { C(0xe3dcc6) },
        );
    }
    for (at, size, leaf) in SHRUBS {
        outdoors::shrub(s, at, size * 0.62, leaf);
    }
    for (at, tall) in HEAPS {
        let y = map::ground(at);
        lathe(
            s,
            C(0xcbb48c),
            [at.x, at.y],
            &[
                (y - 0.1, tall * 2.0),
                (y + tall * 0.55, tall * 1.1),
                (y + tall * 0.92, tall * 0.4),
                (y + tall, 0.0),
            ],
            14,
            0.0,
        );
    }
    for (i, p) in [
        vec2(2889.9, -5391.0),
        vec2(2890.6, -5391.5),
        vec2(2889.7, -5391.8),
        vec2(2890.3, -5392.2),
    ]
    .into_iter()
    .enumerate()
    {
        outdoors::boulder(s, p, map::ground(p), 0.3 + 0.06 * (i % 3) as f32);
    }
    super::super::fort_hawkins::grounds::flag(s, FLAGPOLE, map::ground(FLAGPOLE), 9.0, vec2(-0.8, 0.5));
    for (at, ahead, ink) in TRACTORS {
        tractor(s, at, ahead.normalize(), ink);
    }
    for line in FENCES {
        outdoors::fence(s, line, 1.6, (0.16, 0.01), Mat::Steel);
    }
    practice_tee(s);
    // The low edge of old ties along the car park.
    for i in 0..32 {
        let [a, b] = [i as f32, i as f32 + 0.94].map(|t| vec2(2876.4, -5503.0).lerp(vec2(2861.2, -5418.0), t / 32.0));
        let [a, b] = [a, b].map(|p| outdoors::up(p, 0.06));
        block(
            s,
            C(0xb5ae9f),
            (a + b) / 2.0,
            (b - a).normalize(),
            vec3(a.distance(b), 0.16, 0.18),
        );
    }
}

/// Pipes on the ground between those who practise, and stands for their bags.
fn practice_tee(s: &mut Scene) {
    for i in 0..15 {
        let p = vec2(2926.0 + 3.6 * i as f32, -5349.0 - 0.35 * i as f32);
        block(
            s,
            C(0xe6e3d8),
            outdoors::up(p, 0.04),
            vec3(0.12, 0.0, 1.0).normalize(),
            vec3(1.3, 0.09, 0.09),
        );
        if i % 3 == 1 {
            let y = map::ground(p + vec2(1.8, -1.6));
            let q = p + vec2(1.8, -1.6);
            for d in [vec2(-0.2, 0.0), vec2(0.2, 0.0), vec2(0.0, -0.25)] {
                drum(
                    s,
                    C(0x3a3b3c),
                    [(q + d).x, (q + d).y],
                    (y - 0.05, 0.014),
                    (y + 0.72, 0.014),
                    5,
                    0.0,
                );
            }
            block(
                s,
                C(0x3a3b3c),
                vec3(q.x, y + 0.72, q.y - 0.05),
                Vec3::X,
                vec3(0.5, 0.03, 0.3),
            );
        }
    }
}

/// A roof of two slopes on a site, with ribs down it, the board at its edges and its underside.
fn tin_roof(
    s: &mut Scene,
    site: &Site,
    [u0, v0, u1, v1]: [f32; 4],
    along: bool,
    [low, high]: [f32; 2],
    inks: [Ink; 3],
) {
    let place = |t: f32, w: f32, y: f32| if along { [t, y, w] } else { [w, y, t] };
    let ([a, b], [near, far]) = if along {
        ([u0, u1], [v0, v1])
    } else {
        ([v0, v1], [u0, u1])
    };
    let ridge = (near + far) / 2.0;
    for edge in [near, far] {
        let corners = [
            place(a, edge, low),
            place(b, edge, low),
            place(b, ridge, high),
            place(a, ridge, high),
        ];
        site.slope(s, [inks[0], inks[2]], &corners);
        let count = ((b - a) / 0.8) as usize;
        for i in 0..=count {
            let t = a + 0.03 + (b - a - 0.06) * i as f32 / count as f32;
            let [p, q] = [place(t, edge, low + 0.012), place(t, ridge, high + 0.012)].map(|[u, y, v]| site.p3(u, y, v));
            beam(s, inks[1], p, q, [0.04, 0.035]);
        }
        for (p, q) in [
            (corners[0], corners[1]),
            (corners[1], corners[2]),
            (corners[3], corners[0]),
        ] {
            let [p, q] = [p, q].map(|[u, y, v]| site.p3(u, y - 0.105, v));
            beam(s, inks[1], p, q, [0.04, 0.17]);
        }
    }
}

fn cart_shed(s: &mut Scene) {
    let cream = C(0xd8cda9);
    tin_roof(
        s,
        &SHED,
        SHED_ROOF,
        true,
        [SHED_EAVES, SHED_RIDGE],
        [RUST, C(0x84553f), C(0x8c8478)],
    );
    let [u0, v0, u1, v1] = [0.4, 0.4, SHED_ROOF[2] - 0.4, SHED_ROOF[3] - 0.4];
    for (u, v) in [
        ([u0, u1], [v1 - 0.12, v1]),
        ([u0, u0 + 0.12], [v0, v1 - 0.12]),
        ([u1 - 0.12, u1], [v0, v1 - 0.12]),
    ] {
        SHED.cuboid(s, cream, u, [38.4, SHED_EAVES - 0.02], v);
    }
    for [u, v] in shed_posts() {
        let top = SHED_EAVES + (SHED_RIDGE - SHED_EAVES) * (1.0 - (v - 5.95).abs() / 5.95) - 0.06;
        SHED.cuboid(s, cream, [u - 0.07, u + 0.07], [38.5, top], [v - 0.07, v + 0.07]);
    }
    SHED.cuboid(
        s,
        cream,
        [u0 + 0.12, u1 - 0.12],
        [SHED_EAVES - 0.3, SHED_EAVES - 0.02],
        [0.44, 0.56],
    );
    for i in 0..3 {
        let u = 6.0 + 13.0 * i as f32;
        SHED.cuboid(
            s,
            M(Mat::SignGlow),
            [u - 0.6, u + 0.6],
            [SHED_EAVES + 0.2, SHED_EAVES + 0.25],
            [5.4, 5.6],
        );
    }
}

fn pavilion(s: &mut Scene) {
    let y = map::ground(PAVILION.at(1.92, 3.05));
    let (low, high) = (y + 2.55, y + 3.45);
    let [u0, v0, u1, v1] = PAVILION_ROOF;
    tin_roof(
        s,
        &PAVILION,
        PAVILION_ROOF,
        false,
        [low, high],
        [C(0x41604f), C(0x345042), C(0xd5d0bd)],
    );
    let ridge = (u0 + u1) / 2.0;
    for [u, v] in pavilion_posts() {
        PAVILION.cuboid(
            s,
            POSTS,
            [u - 0.06, u + 0.06],
            [y - 0.2, low + 0.12],
            [v - 0.06, v + 0.06],
        );
    }
    for v in [0.6, 3.05, 5.5] {
        let [a, b, c] = [[0.5, low + 0.1], [3.35, low + 0.1], [ridge, high - 0.14]].map(|[u, y]| PAVILION.p3(u, y, v));
        for (p, q) in [(a, b), (a, c), (b, c), ((a + b) / 2.0, c)] {
            beam(s, POSTS, p, q, [0.07, 0.09]);
        }
    }
    for u in [0.5, 3.35] {
        beam(
            s,
            POSTS,
            PAVILION.p3(u, low + 0.1, v0 + 0.1),
            PAVILION.p3(u, low + 0.1, v1 - 0.1),
            [0.08, 0.12],
        );
    }
    let front = PAVILION.facing(0.55);
    slab(
        s,
        C(0x22262a),
        front,
        [ridge - 0.34, ridge + 0.34],
        [low + 0.18, low + 0.5],
        [0.0, 0.04],
    );
    for i in 0..3 {
        slab(
            s,
            C(0xd8d4c6),
            front,
            [ridge - 0.26, ridge + 0.26 - 0.08 * i as f32],
            [low + 0.4 - 0.08 * i as f32, low + 0.43 - 0.08 * i as f32],
            [0.04, 0.05],
        );
    }
    PAVILION.cuboid(
        s,
        M(Mat::SignGlow),
        [ridge - 0.06, ridge + 0.06],
        [high - 0.26, high - 0.22],
        [2.6, 3.0],
    );
    for v in PICNIC {
        let green = C(0x2f5e43);
        for (us, ys, half) in [
            ([1.62, 2.23], [0.7, 0.75], 0.75),
            ([1.05, 1.32], [0.42, 0.46], 0.75),
            ([2.53, 2.8], [0.42, 0.46], 0.75),
        ] {
            PAVILION.cuboid(s, green, us, ys.map(|h| y + h), [v - half, v + half]);
        }
        for w in [-0.5, 0.5] {
            PAVILION.cuboid(
                s,
                POSTS,
                [1.1, 2.75],
                [y + 0.36, y + 0.42],
                [v + w - 0.03, v + w + 0.03],
            );
            for [a, b] in [[1.3, 1.75], [2.55, 2.1]] {
                beam(
                    s,
                    POSTS,
                    PAVILION.p3(a, y - 0.03, v + w),
                    PAVILION.p3(b, y + 0.71, v + w),
                    [0.05, 0.05],
                );
            }
        }
    }
}

fn barn(s: &mut Scene) {
    let green = C(0x6d8068);
    tin_roof(
        s,
        &BARN,
        [-0.3, -0.3, SPLIT, 9.2],
        true,
        [48.05, 48.65],
        [BROWN, C(0x573129), C(0x8c8478)],
    );
    tin_roof(
        s,
        &BARN,
        [SPLIT + 0.02, -0.25, BARN_LONG + 0.3, 9.15],
        true,
        [47.9, 48.2],
        [TIN, C(0x8d8d88), C(0x8c8478)],
    );
    BARN.cuboid(s, green, [0.0, BARN_LONG], [44.0, 48.0], [0.0, 8.9]);
    let ends = [(BARN.left(0.0), 48.0, 48.58), (BARN.right(BARN_LONG), 47.9, 48.14)];
    for (f, low, high) in ends {
        let side = if f.right.dot(BARN.p3(0.0, 0.0, 1.0) - BARN.p3(0.0, 0.0, 0.0)) > 0.0 {
            1.0
        } else {
            -1.0
        };
        poly(
            s,
            green,
            f,
            &if side > 0.0 {
                [[0.0, low - 0.1], [8.9, low - 0.1], [4.45, high]]
            } else {
                [[-8.9, low - 0.1], [0.0, low - 0.1], [-4.45, high]]
            },
            0.004,
        );
    }
    // Ribs, the large doors to the yard, and a small one.
    let front = BARN.facing(0.0);
    let back = BARN.behind(8.9);
    for i in 1..62 {
        let u = 0.6 * i as f32;
        // Over a door, a rib starts above it.
        let door = BARN_DOORS.iter().find(|(at, half, _)| (u - at).abs() < half + 0.03);
        let foot = door.map_or(44.0, |&(at, _, tall)| map::ground(BARN.at(at, -0.5)) + tall - 0.06);
        for (f, u, foot) in [(front, u, foot), (back, -u, 44.0)] {
            slab(s, C(0x61735d), f, [u - 0.02, u + 0.02], [foot, 47.95], [-0.01, 0.02]);
        }
    }
    for (u, half, tall) in BARN_DOORS {
        let y = map::ground(BARN.at(u, -0.5)) - 0.05;
        slab(s, C(0xb9b8ae), front, [u - half, u + half], [y, y + tall], [0.0, 0.05]);
        for k in 1..6 {
            slab(
                s,
                C(0x92918a),
                front,
                [u - half, u + half],
                [y + tall * k as f32 / 6.0 - 0.01, y + tall * k as f32 / 6.0 + 0.01],
                [0.05, 0.058],
            );
        }
    }
    let y = map::ground(BARN.at(6.6, -0.5)) - 0.03;
    slab(s, C(0x4a5a4a), front, [6.15, 7.05], [y, y + 2.05], [0.0, 0.045]);
    // The roof that leans on it.
    let [u0, v0, u1, _] = LEAN;
    BARN.slope(
        s,
        [TIN, C(0x8c8478)],
        &[[u0, 47.45, v0], [u1, 47.45, v0], [u1, 47.88, -0.32], [u0, 47.88, -0.32]],
    );
    for u in [13.0, 17.0] {
        BARN.cuboid(s, C(0x6f6658), [u - 0.07, u + 0.07], [44.0, 47.42], [-5.97, -5.83]);
    }
    beam(
        s,
        C(0x6f6658),
        BARN.p3(u0, 47.38, -5.9),
        BARN.p3(u1, 47.38, -5.9),
        [0.08, 0.14],
    );
    // The vents along its ridge.
    for u in [5.0, 13.4] {
        BARN.cuboid(s, C(0x5a332b), [u - 0.9, u + 0.9], [48.5, 48.85], [4.2, 4.7]);
    }
}

fn shop(s: &mut Scene) {
    let [u0, v0, u1, v1] = SHOP_WALLS;
    SHOP.cuboid(s, C(0xcfc8b6), [u0, u1], [43.3, 46.8], [v0, v1]);
    tin_roof(
        s,
        &SHOP,
        [0.0, 0.0, 9.8, 9.6],
        true,
        [46.75, 47.25],
        [BROWN, C(0x573129), C(0x8c8478)],
    );
    for (f, a, b) in [(SHOP.left(u0), -v1, -v0), (SHOP.right(u1), v0, v1)] {
        poly(
            s,
            C(0xcfc8b6),
            f,
            &[[a, 46.7], [b, 46.7], [(a + b) / 2.0, 47.17]],
            0.004,
        );
    }
    for (row, y) in (0..16).map(|i| (i, 43.5 + 0.2 * i as f32)) {
        for (f, a, b) in [
            (SHOP.facing(v0), u0, u1),
            (SHOP.right(u1), v0, v1),
            (SHOP.left(u0), -v1, -v0),
            (SHOP.behind(v1), -u1, -u0),
        ] {
            slab(
                s,
                C(0xb8b19f),
                f,
                [a, b],
                [y - 0.006, y + 0.006],
                [-0.01, 0.005 + 0.0004 * (row % 2) as f32],
            );
        }
    }
    let front = SHOP.facing(v0);
    let y = 43.85;
    slab(s, C(0xb9b8ae), front, [1.2, 4.0], [y, y + 2.6], [0.0, 0.05]);
    slab(s, C(0x4a5a4a), front, [5.4, 6.3], [y, y + 2.05], [0.0, 0.05]);
    slab(s, M(Mat::Glass), front, [6.9, 7.7], [y + 1.0, y + 1.9], [0.0, 0.03]);
    // The posts of its porch at the south end.
    for v in PORCH {
        SHOP.cuboid(
            s,
            C(0x6f6658),
            [9.5, 9.62],
            [43.3, 46.72 + 0.5 * (1.0 - (v - 4.8_f32).abs() / 4.8) - 0.1],
            [v - 0.06, v + 0.06],
        );
    }
}

fn wheel(r: f32) -> Vec<[f32; 2]> {
    (0..14)
        .map(|i| (Vec2::from_angle(i as f32 * std::f32::consts::TAU / 14.0) * r).into())
        .collect()
}

/// A golf cart.
fn cart(s: &mut Scene, at: Vec2, ahead: Vec2, body: Ink) {
    let y = map::ground(at);
    let (along, side) = (vec3(ahead.x, 0.0, ahead.y), vec3(-ahead.y, 0.0, ahead.x));
    let put = |a: f32, h: f32, b: f32| vec3(at.x, y + h, at.y) + along * a + side * b;
    let dark = C(0x25282a);
    block(s, dark, put(0.05, 0.3, 0.0), along, vec3(2.2, 0.12, 1.02));
    block(s, body, put(0.85, 0.58, 0.0), along, vec3(0.5, 0.44, 1.06));
    block(s, body, put(-0.55, 0.52, 0.0), along, vec3(0.86, 0.34, 1.12));
    block(s, C(0xcabd9b), put(-0.3, 0.74, 0.0), along, vec3(0.5, 0.12, 1.0));
    block(s, C(0xcabd9b), put(-0.56, 1.0, 0.0), along, vec3(0.1, 0.4, 1.0));
    block(s, body, put(-0.15, 1.83, 0.0), along, vec3(1.75, 0.07, 1.14));
    for (a, b) in [(0.62, 0.5), (0.62, -0.5), (-0.95, 0.5), (-0.95, -0.5)] {
        beam(
            s,
            dark,
            put(a + if a > 0.0 { 0.1 } else { 0.0 }, 0.7, b),
            put(a, 1.8, b),
            [0.035, 0.035],
        );
    }
    for (a, b) in [(0.8, 0.5), (0.8, -0.5), (-0.75, 0.5), (-0.75, -0.5)] {
        let f = Face::new(put(a, 0.225, b), side * b.signum());
        prism(s, C(0x1d1e1f), f, &wheel(0.225), [-0.1, 0.09]);
        disc(s, C(0xc9ccce), f, [0.0, 0.0], 0.12, 0.1);
    }
}

fn tractor(s: &mut Scene, at: Vec2, ahead: Vec2, paint: Ink) {
    let y = map::ground(at);
    let (along, side) = (vec3(ahead.x, 0.0, ahead.y), vec3(-ahead.y, 0.0, ahead.x));
    let put = |a: f32, h: f32, b: f32| vec3(at.x, y + h, at.y) + along * a + side * b;
    block(s, C(0x2b2d2e), put(0.1, 0.55, 0.0), along, vec3(2.6, 0.24, 0.42));
    block(s, paint, put(0.85, 0.95, 0.0), along, vec3(1.2, 0.6, 0.56));
    block(s, C(0x232526), put(-0.65, 1.02, 0.0), along, vec3(0.45, 0.12, 0.45));
    block(s, C(0x232526), put(-0.86, 1.25, 0.0), along, vec3(0.08, 0.4, 0.45));
    for b in [-0.62, 0.62] {
        block(s, paint, put(-0.72, 1.22, b), along, vec3(0.9, 0.06, 0.3));
        beam(
            s,
            C(0x232526),
            put(-1.05, 1.2, b * 0.85),
            put(-1.05, 2.15, b * 0.85),
            [0.05, 0.05],
        );
        for (a, r) in [(-0.72, 0.58), (1.05, 0.34)] {
            let f = Face::new(put(a, r, b), side * b.signum());
            prism(s, C(0x1d1e1f), f, &wheel(r), [-0.12, 0.14]);
            disc(s, C(0xcfc9a5), f, [0.0, 0.0], r * 0.5, 0.15);
        }
    }
    block(s, C(0x232526), put(-1.05, 2.15, 0.0), side, vec3(1.1, 0.05, 0.05));
}
