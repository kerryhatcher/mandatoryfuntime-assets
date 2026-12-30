//! The walk up from Walnut Street with its lamps, the brick walks, the court with its wall, and the playground.

use super::*;

/// The sills of the two front doors.
pub const SILL: f32 = -0.4;
pub const PARISH_SILL: f32 = -0.45;
const DOOR: f32 = 87.2;
const PARISH_DOOR: f32 = 116.9;
const STREET: f32 = -199.7;
/// The top of the walk from the street, where the steps to the church start.
const FRONT: f32 = -191.2;

/// Trees as place, crown and height, from the aerial and the lidar.
pub const TREES: [[f32; 4]; 9] = [
    [76.5, -191.0, 3.6, 7.2],
    [98.2, -190.0, 3.8, 6.4],
    [100.0, -178.5, 2.8, 7.4],
    [107.0, -176.6, 2.2, 8.0],
    [106.0, -167.0, 2.2, 8.0],
    [126.6, -182.2, 2.2, 7.8],
    [104.4, -146.6, 2.2, 6.8],
    [113.4, -193.4, 1.3, 4.0],
    [121.0, -193.4, 1.3, 4.0],
];
const WALKS: [(&[Vec2], f32, Mat); 5] = [
    (&[vec2(DOOR, -201.0), vec2(DOOR, -189.6)], 3.0, Mat::Concrete),
    (
        &[vec2(PARISH_DOOR, -201.0), vec2(PARISH_DOOR, -181.0)],
        1.9,
        Mat::Concrete,
    ),
    (
        &[
            vec2(PARISH_DOOR, -183.4),
            vec2(102.6, -183.4),
            vec2(102.6, -165.0),
            vec2(107.6, -164.2),
        ],
        1.8,
        Mat::RedPaver,
    ),
    (
        &[vec2(92.8, -131.0), vec2(92.8, -149.6), vec2(105.6, -149.4)],
        1.7,
        Mat::Concrete,
    ),
    (
        &[vec2(92.8, -137.0), vec2(105.0, -137.0), vec2(105.0, -143.4)],
        1.6,
        Mat::Concrete,
    ),
];
const LAWNS: [[f32; 4]; 3] = [
    [73.0, -199.4, 127.2, -178.8],
    [95.4, -178.8, 109.5, -161.8],
    [94.0, -148.0, 104.0, -138.0],
];
const BEDS: [[f32; 4]; 4] = [
    [79.6, -187.6, 83.8, -184.2],
    [90.8, -187.6, 95.2, -184.2],
    [110.0, -181.4, 114.8, -179.2],
    [119.0, -181.4, 124.4, -179.2],
];
/// Walls: the brick one on the alley with a gate in it, and the one round the playground.
const COURT: [[Vec2; 2]; 2] = [
    [vec2(89.6, -133.2), vec2(91.8, -133.2)],
    [vec2(93.8, -133.2), vec2(108.2, -133.2)],
];
const YARD: [Vec2; 4] = [
    vec2(127.2, -147.4),
    vec2(127.2, -132.4),
    vec2(125.4, -130.2),
    vec2(119.8, -130.2),
];

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    flight(&mut m, DOOR, TOWER[1], 1.64, SILL, [1.72, 2.4, 1.3]);
    flight(&mut m, PARISH_DOOR, PARISH[1], 0.95, PARISH_SILL, [1.1, 1.6, 1.3]);
    m
});

/// A landing before a door, with steps down to the ground. The sizes are half its width, how far it comes out from
/// the wall, and how long the steps are.
fn flight(m: &mut Model, x: f32, wall: f32, rail: f32, sill: f32, [half, deep, long]: [f32; 3]) {
    m.floor(
        rect([x - half, wall - deep, x + half, wall + 0.02]),
        sill,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.solid(
        Mat::Concrete,
        rect([x - half, wall - deep, x + half, wall]),
        FOOT,
        sill - 0.1,
    );
    let (foot, head) = (vec2(x, wall - deep - long), vec2(x, wall - deep));
    let low = map::ground(foot);
    outdoors::steps(m, foot, head, half * 2.0, [low, sill], Mat::Concrete);
    for way in [-1.0, 1.0] {
        outdoors::handrail(
            m,
            foot + Vec2::X * way * rail,
            head + Vec2::X * way * rail,
            [low, sill],
            Mat::Metal,
        );
    }
}

/// The low stone walls beside the walk to the church.
fn curbs() -> [[Vec2; 2]; 2] {
    [-1.75, 1.75].map(|u| [vec2(DOOR + u, STREET + 0.5), vec2(DOOR + u, FRONT)])
}

fn posts() -> [Vec2; 2] {
    [-1.95, 1.95].map(|u| vec2(DOOR + u, STREET))
}

fn bushes() -> impl Iterator<Item = (Vec2, f32)> {
    let row = |x0: f32, x1: f32, z: f32, size: f32| {
        (0..=((x1 - x0) / (size * 2.0)) as usize).map(move |i| (vec2(x0 + size + i as f32 * size * 2.0, z), size))
    };
    row(79.4, 82.4, -185.8, 0.7)
        .chain(row(91.4, 94.4, -185.8, 0.7))
        .chain(row(110.4, 113.6, -180.4, 0.6))
        .chain(row(119.4, 123.0, -180.4, 0.6))
        .chain([
            (vec2(80.6, -195.4), 0.75),
            (vec2(92.6, -195.6), 0.8),
            (vec2(94.6, -150.9), 0.6),
            (vec2(99.4, -150.6), 0.7),
        ])
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for lawn in LAWNS {
        s.lay(tile, Mat::Lawn, &rect(lawn), 1);
    }
    for (line, wide, mat) in WALKS {
        s.lay_path(tile, mat, line, wide, 3);
    }
    for bed in BEDS {
        s.lay(tile, Mat::Mulch, &rect(bed), 2);
    }
    for [x, z, ..] in &TREES[7..] {
        s.lay(tile, Mat::Mulch, &outdoors::round(vec2(*x, *z), 1.7, 16), 2);
    }
    s.lay(tile, Mat::Mulch, &rect([119.7, -147.4, 127.0, -130.4]), 2);
}

/// A wall that follows the ground, with a coping.
fn low_wall(s: &mut Scene, line: &[Vec2], high: f32, thick: f32, [paint, cap]: [Ink; 2]) {
    for (a, b) in outdoors::pieces(line, 2.0) {
        let y = map::ground(a).max(map::ground(b));
        let (way, middle) = ((b - a).normalize(), (a + b) / 2.0);
        let level = Vec3::new(way.x, 0.0, way.y);
        let long = a.distance(b);
        ink(s, paint, |batch| {
            batch.block(
                Vec3::new(middle.x, y + (high - 0.7) / 2.0, middle.y),
                level,
                Vec3::new(long, high + 0.7, thick),
            )
        });
        ink(s, cap, |batch| {
            batch.block(
                Vec3::new(middle.x, y + high + 0.05, middle.y),
                level,
                Vec3::new(long + 0.04, 0.1, thick + 0.12),
            )
        });
    }
}

pub fn draw(s: &mut Scene) {
    let stone = [C(0xb5ab99), C(0xc4bbaa)];
    for line in curbs() {
        low_wall(s, &line, 0.42, 0.3, stone);
    }
    // A stone block with a sunk arch on each side of the walk, and a lamp with a white globe on it.
    for p in posts() {
        let y = map::ground(p);
        cube(
            s,
            stone[0],
            [p.x - 0.42, p.x + 0.42],
            [y - 0.4, y + 0.95],
            [p.y - 0.42, p.y + 0.42],
        );
        cube(
            s,
            stone[1],
            [p.x - 0.48, p.x + 0.48],
            [y + 0.95, y + 1.07],
            [p.y - 0.48, p.y + 0.48],
        );
        let f = Face::new(Vec3::new(p.x, y, p.y - 0.42), Vec3::NEG_Z);
        poly(s, C(0x857c6c), f, &pointed(0.0, 0.17, 0.2, 0.5), 0.01);
        lathe(
            s,
            M(Mat::Metal),
            p.into(),
            &[
                (y + 1.07, 0.2),
                (y + 1.25, 0.18),
                (y + 1.35, 0.08),
                (y + 2.5, 0.06),
                (y + 2.58, 0.15),
                (y + 2.66, 0.12),
            ],
            10,
            0.0,
        );
        s.mat(Mat::LampPale)
            .tuft(Vec3::new(p.x, y + 2.86, p.y), Vec3::splat(0.23));
    }
    for (p, size) in bushes() {
        shrub(s, p, size, Mat::DarkLeaf);
    }
    for line in COURT {
        low_wall(s, &line, 1.9, 0.32, [BRICK, C(0x7f4632)]);
    }
    for x in [91.8, 93.8] {
        let y = map::ground(vec2(x, -133.2));
        cube(
            s,
            C(0xe3ddd0),
            [x - 0.25, x + 0.25],
            [y - 0.4, y + 2.2],
            [-133.45, -132.95],
        );
    }
    low_wall(s, &YARD, 1.5, 0.25, [TAN, STONE]);
    playground(s);
    sign(s);
}

/// A deck with a roof, two slides and posts.
fn playground(s: &mut Scene) {
    let y = map::ground(vec2(122.8, -138.0));
    let (green, post) = (C(0x2f9079), C(0x8d6f52));
    for (x, z) in [(122.0, -139.6), (123.6, -139.6), (122.0, -138.0), (123.6, -138.0)] {
        cube(s, post, [x - 0.06, x + 0.06], [y - 0.3, y + 2.9], [z - 0.06, z + 0.06]);
    }
    cube(s, green, [121.9, 123.7], [y + 1.2, y + 1.3], [-139.7, -137.9]);
    lathe(
        s,
        green,
        [122.8, -138.8],
        &[(y + 2.85, 0.01), (y + 2.86, 1.4), (y + 3.7, 0.02)],
        4,
        FRAC_PI_4,
    );
    let mut slide = |low: Vec3, high: Vec3, across: Vec3| {
        let line = (high - low).normalize();
        let up = line.cross(across).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        ink(s, green, |batch| {
            batch.tilted_block((low + high) / 2.0, line, up, Vec3::new(low.distance(high), 0.08, 0.6))
        });
    };
    slide(
        Vec3::new(122.8, y + 0.2, -134.8),
        Vec3::new(122.8, y + 1.26, -137.9),
        Vec3::X,
    );
    slide(
        Vec3::new(122.8, y + 0.2, -141.8),
        Vec3::new(122.8, y + 1.26, -139.7),
        Vec3::X,
    );
}

/// The marker on its post beside the walk. Its words are in `src/city/markers.rs`.
fn sign(s: &mut Scene) {
    let p = vec2(83.4, -197.6);
    let f = Face::new(up(p, 0.0), Vec3::NEG_Z);
    slab(s, M(Mat::Metal), f, [-0.04, 0.04], [-0.3, 1.2], [-0.04, 0.04]);
    slab(s, C(0x3c5a48), f, [-0.5, 0.5], [1.2, 2.2], [-0.03, 0.03]);
    disc(s, C(0xc9b46a), f, [0.0, 2.0], 0.1, 0.04);
    for i in 0..5 {
        slab(
            s,
            C(0xc9b46a),
            f,
            [-0.4, 0.4],
            [1.3 + i as f32 * 0.11, 1.33 + i as f32 * 0.11],
            [0.03, 0.035],
        );
    }
}
