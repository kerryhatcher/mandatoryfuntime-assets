//! The grounds: the bank with its brick walls to both streets, the concrete steps, the walk, the drive, and the young shrubs
//! in two rows. Places are on the map unless they are said to be `[u, v]`.

use super::*;
use outdoors::shrub;

/// The lot, with the bank to the side street that belongs to its yard.
pub const LOT: [[f32; 2]; 5] = [
    [-3.4, 1858.6],
    [42.4, 1859.1],
    [42.4, 1877.5],
    [38.8, 1883.6],
    [-3.3, 1883.6],
];

/// The surveyed ground every five metres from here. At the corner of the streets it is that of the sidewalk, outside the
/// wall. By the concrete steps it is a little lower than it is, so that they lie
/// on it.
const CORNER: Vec2 = Vec2::new(-5.0, 1855.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 11]; 7] = [
    [32.07, 31.92, 31.78, 31.57, 31.71, 31.83, 31.91, 32.10, 31.71, 30.21, 28.21],
    [34.05, 33.30, 33.26, 33.18, 32.94, 32.80, 32.75, 32.68, 32.21, 31.20, 28.53],
    [34.36, 33.58, 33.47, 33.42, 33.23, 32.98, 32.99, 32.94, 32.75, 31.71, 28.95],
    [34.50, 33.67, 33.50, 33.39, 33.38, 33.35, 33.40, 33.26, 33.14, 31.90, 29.28],
    [34.40, 33.75, 33.50, 33.32, 33.50, 33.65, 33.70, 33.60, 33.22, 32.04, 29.64],
    [33.92, 33.82, 33.50, 32.91, 33.10, 33.05, 32.90, 33.00, 33.12, 31.30, 30.40],
    [33.47, 33.18, 32.85, 32.47, 32.18, 31.85, 31.51, 31.20, 30.95, 30.77, 30.63],
];

/// The height of a point of the ground grid, which is `natural` away from here. The streets keep their own.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.x > 43.0 || p.y > 1884.0 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

const DRIVE: [[f32; 2]; 8] = [
    [6.4, 1883.8],
    [8.3, 1881.4],
    [8.9, 1876.0],
    [7.0, 1868.6],
    [10.1, 1867.6],
    [12.4, 1874.2],
    [12.4, 1881.2],
    [14.2, 1883.8],
];
const WALK: [[f32; 4]; 2] = [[12.3, 1876.2, 25.5, 1877.1], [23.85, 1876.7, 25.7, 1878.2]];
/// The concrete steps: `[u, v]` of the middle of their foot and their head, and how wide they are.
const STEPS: ([f32; 2], [f32; 2], f32) = ([0.8, -8.3], [0.8, -3.1], 1.2);

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LOT.to_vec()), 1);
    // Bare earth round the house and under the trees.
    s.lay(
        tile,
        Mat::Dirt,
        &on_map(&[
            [-10.4, -0.9],
            [9.6, -0.9],
            [12.6, 3.0],
            [12.2, 10.6],
            [7.6, 11.4],
            [7.6, 15.9],
            [-10.4, 15.9],
        ]),
        2,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &wound(vec![
            [-3.4, 1858.6],
            [18.0, 1858.8],
            [16.5, 1861.6],
            [9.0, 1864.6],
            [2.0, 1865.4],
            [-3.4, 1868.0],
        ]),
        3,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &wound(vec![
            [31.8, 1858.9],
            [42.2, 1859.1],
            [41.8, 1864.0],
            [36.8, 1865.6],
            [32.4, 1863.6],
        ]),
        3,
    );
    s.lay(tile, Mat::Concrete, &wound(DRIVE.to_vec()), 4);
    for r in WALK {
        s.lay(tile, Mat::Concrete, &wound(outdoors::rect(r)), 4);
    }
    for [x, z] in YOUNG {
        s.lay(tile, Mat::Mulch, &wound(outdoors::round(Vec2::new(x, z), 0.5, 10)), 3);
    }
}

/// The young shrubs of the aerial photo of 2025, in two rows.
const YOUNG: [[f32; 2]; 11] = [
    [14.7, 1879.3],
    [18.2, 1879.3],
    [21.9, 1879.3],
    [27.6, 1879.0],
    [30.7, 1879.0],
    [34.2, 1879.0],
    [38.0, 1878.6],
    [38.2, 1867.1],
    [38.2, 1870.0],
    [38.2, 1873.1],
    [38.3, 1876.0],
];

/// Older ones: places, their size and their leaves.
const OLD: [([f32; 2], f32, Mat); 7] = [
    ([29.9, 1874.9], 0.75, Mat::DarkLeaf),
    ([34.6, 1870.8], 0.6, Mat::FreshLeaf),
    ([33.0, 1861.2], 0.8, Mat::DarkLeaf),
    ([17.0, 1859.6], 0.7, Mat::FreshLeaf),
    ([12.6, 1860.6], 0.8, Mat::DarkLeaf),
    ([4.4, 1862.2], 0.9, Mat::FreshLeaf),
    ([-0.9, 1866.6], 0.9, Mat::DarkLeaf),
];

/// The brick walls that hold up the bank: to Second Street and round the corner, and beside the concrete steps.
const WALLS: [&[[f32; 2]]; 3] = [
    &[
        [42.2, 1860.0],
        [42.25, 1866.0],
        [42.2, 1872.0],
        [41.8, 1876.6],
        [40.4, 1880.4],
        [38.4, 1882.7],
        [34.0, 1883.1],
        [30.0, 1883.15],
        [25.55, 1883.2],
    ],
    &[[24.05, 1883.2], [19.0, 1883.25], [14.7, 1883.3]],
    &[[5.8, 1883.3], [1.0, 1883.4], [-3.2, 1883.4]],
];

/// Their parts, short enough to follow the ground.
fn walls() -> impl Iterator<Item = (Vec2, Vec2)> {
    WALLS.iter().flat_map(|line| line.windows(2)).flat_map(|w| {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let count = a.distance(b).ceil() as usize;
        (0..count).map(move |i| {
            (
                a.lerp(b, i as f32 / count as f32),
                a.lerp(b, (i + 1) as f32 / count as f32),
            )
        })
    })
}

/// How high a wall is at a place on it.
fn height(p: Vec2) -> f32 {
    map::ground(p) + 0.28
}

pub fn build(m: &mut Model) {
    let ([u, foot], [_, head], wide) = STEPS;
    let low = map::ground(at(u, foot)) + 0.02;
    outdoors::steps(
        m,
        at(u, foot),
        at(u, head),
        wide,
        [low, map::ground(at(u, head)) + 0.03],
        Mat::Concrete,
    );
}

pub fn draw(s: &mut Scene) {
    for p in YOUNG {
        shrub(s, p.into(), 0.45, Mat::FreshLeaf);
    }
    for (p, size, leaf) in OLD {
        shrub(s, p.into(), size, leaf);
    }
    let brick = C(0x7e4f42);
    for (a, b) in walls() {
        let (d, long) = ((b - a).normalize(), a.distance(b));
        let tops = [height(a), height(b)];
        let low = map::ground(a).min(map::ground(b)) - 0.9;
        for (from, way, tops) in [(a, d, tops), (b, -d, [tops[1], tops[0]])] {
            let out = Vec2::new(-way.y, way.x);
            let f = Face::new(
                Vec3::new(from.x + out.x * 0.13, 0.0, from.y + out.y * 0.13),
                Vec3::new(out.x, 0.0, out.y),
            );
            poly(
                s,
                brick,
                f,
                &[[0.0, low], [long, low], [long, tops[1]], [0.0, tops[0]]],
                0.0,
            );
            for i in 1..15 {
                let down = 0.075 * i as f32;
                bar(
                    s,
                    C(0x9d8577),
                    f,
                    [0.0, tops[0] - down],
                    [long, tops[1] - down],
                    0.01,
                    [-0.01, 0.004],
                );
            }
        }
        let end = |p: Vec2, y: f32| Vec3::new(p.x, y + 0.025, p.y);
        beam(s, C(0xb5b0a3), end(a, tops[0]), end(b, tops[1]), [0.33, 0.06]);
        for (p, y) in [(a, tops[0]), (b, tops[1])] {
            block(
                s,
                brick,
                Vec3::new(p.x, (low + y) / 2.0, p.y),
                Vec3::new(d.x, 0.0, d.y),
                Vec3::new(0.262, y - low, 0.268),
            );
        }
    }
    // The low walls beside the concrete steps, which follow them.
    let ([u, foot], [_, head], wide) = STEPS;
    let (low, high) = (map::ground(at(u, foot)), map::ground(at(u, head)));
    for side in [-1.0, 1.0] {
        let u = u + side * (wide / 2.0 + 0.09);
        beam(
            s,
            C(0xb9b5a9),
            SITE.p3(u, low + 0.02, foot + 0.12),
            SITE.p3(u, high + 0.02, head),
            [0.16, 0.42],
        );
    }
}
