//! The community garden by Craft Street: raised beds, and a grid of brick walks.

use super::*;

/// The raised beds: the middle of each, and its width and length.
const BEDS: [(Vec2, f32, f32); 6] = [
    (vec2(-1703.3, 560.9), 2.5, 2.5),
    (vec2(-1696.4, 565.9), 3.3, 10.4),
    (vec2(-1701.6, 570.0), 2.5, 5.4),
    (vec2(-1699.4, 575.0), 2.2, 2.6),
    (vec2(-1694.0, 573.4), 2.6, 3.2),
    (vec2(-1692.9, 578.1), 3.0, 3.8),
];
const ALONG: Vec2 = vec2(0.24, 0.9708);

/// The grid: its north-west corner, the way across and the way down.
const GRID: [Vec2; 3] = [vec2(-1711.6, 582.8), vec2(11.2, -4.1), vec2(5.4, 14.4)];

fn grid(u: f32, v: f32) -> Vec2 {
    GRID[0] + GRID[1] * u + GRID[2] * v
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // One corner of the grid was never laid, or a great tree has had it.
    let lines = [
        [0.0, 0.0, 0.0, 0.73],
        [0.34, 0.0, 0.34, 1.0],
        [0.67, 0.0, 0.67, 1.0],
        [1.0, 0.0, 1.0, 1.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.34, 1.0, 0.34],
        [0.0, 0.69, 1.0, 0.69],
        [0.34, 1.0, 1.0, 1.0],
    ];
    for [u0, v0, u1, v1] in lines {
        let (a, b) = (grid(u0, v0), grid(u1, v1));
        let along = (b - a).normalize() * 0.28;
        s.lay(tile, Mat::RedPaver, &Model::band(a - along, b + along, 0.56), 3);
    }
    s.lay_path(
        tile,
        Mat::RedPaver,
        &[grid(1.0, 1.0), vec2(-1691.4, 592.0), vec2(-1692.7, 588.8)],
        0.6,
        3,
    );
}

pub fn draw(s: &mut Scene) {
    let along = Vec3::new(ALONG.x, 0.0, ALONG.y);
    let across = ALONG.perp();
    for (n, (at, wide, long)) in BEDS.into_iter().enumerate() {
        let base = up(at, 0.0);
        for side in [-1.0, 1.0] {
            let off = across * side * (wide / 2.0 - 0.05);
            s.tinted(0x7a6248, |batch| {
                batch.block(base + Vec3::new(off.x, 0.1, off.y), along, Vec3::new(long, 0.6, 0.1))
            });
            let off = ALONG * side * (long / 2.0 - 0.05);
            s.tinted(0x6f5941, |batch| {
                batch.block(
                    base + Vec3::new(off.x, 0.1, off.y),
                    along,
                    Vec3::new(0.1, 0.58, wide - 0.2),
                )
            });
        }
        s.mat(Mat::Dirt)
            .block(base + Vec3::Y * 0.05, along, Vec3::new(long - 0.2, 0.5, wide - 0.2));
        // Rows of greens.
        let (rows, count) = ((wide / 0.7) as usize, (long / 0.6) as usize);
        for (row, i) in (0..rows).flat_map(|row| (0..count).map(move |i| (row, i))) {
            let p = across * ((row as f32 + 0.5) / rows as f32 - 0.5) * (wide - 0.5)
                + ALONG * ((i as f32 + 0.5) / count as f32 - 0.5) * (long - 0.4);
            let size = 0.14 + 0.12 * s.random();
            let leaf = [Mat::FreshLeaf, Mat::DarkLeaf, Mat::Ivy][(n + row) % 3];
            s.mat(leaf).tuft(
                base + Vec3::new(p.x, 0.3 + size * 0.6, p.y),
                Vec3::new(size, size, size),
            );
        }
    }
}
