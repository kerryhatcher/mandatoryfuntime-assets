//! The low stone walls that hold up the lawns, the curved seats before the pavilion, and the steps.

use super::{
    outdoors::pieces,
    walks::{CORNER_WALK, NORTH_STEPS, PAVILION},
    *,
};

/// Each wall, and how far it stands above the higher ground beside it.
pub const WALLS: [(&[Vec2], f32); 19] = [
    // Along Pursley Street, with a gap at the steps.
    (
        &[
            vec2(-1797.6, 536.0),
            vec2(-1782.0, 530.8),
            vec2(-1767.0, 525.9),
            vec2(-1766.6, 527.8),
        ],
        0.35,
    ),
    (
        &[
            vec2(-1764.0, 527.4),
            vec2(-1764.4, 525.3),
            vec2(-1758.7, 523.9),
            vec2(-1756.8, 524.4),
            vec2(-1756.0, 525.8),
        ],
        0.35,
    ),
    // Three curves at the corner, broken by the walk.
    (&[vec2(-1720.3, 511.4), vec2(-1720.0, 512.6), vec2(-1718.5, 515.0)], 0.3),
    (&[vec2(-1713.9, 517.0), vec2(-1713.2, 516.3), vec2(-1711.3, 516.2)], 0.3),
    (
        &[
            vec2(-1726.2, 513.8),
            vec2(-1725.2, 516.5),
            vec2(-1723.0, 519.2),
            vec2(-1721.2, 520.6),
        ],
        0.35,
    ),
    (
        &[vec2(-1716.7, 522.4), vec2(-1713.0, 523.0), vec2(-1709.0, 522.5)],
        0.35,
    ),
    (
        &[
            vec2(-1732.2, 516.9),
            vec2(-1730.7, 520.0),
            vec2(-1728.0, 523.0),
            vec2(-1724.1, 526.4),
        ],
        0.35,
    ),
    (
        &[
            vec2(-1719.6, 528.5),
            vec2(-1716.0, 529.2),
            vec2(-1711.5, 529.4),
            vec2(-1707.3, 529.0),
        ],
        0.35,
    ),
    // Beside the east walk.
    (
        &[vec2(-1720.6, 541.0), vec2(-1717.0, 542.0), vec2(-1713.0, 542.0)],
        0.35,
    ),
    (&[vec2(-1707.7, 541.5), vec2(-1703.6, 540.9)], 0.35),
    (
        &[
            vec2(-1720.0, 545.5),
            vec2(-1716.6, 544.9),
            vec2(-1710.0, 544.8),
            vec2(-1702.8, 543.4),
        ],
        0.2,
    ),
    (
        &[
            vec2(-1721.0, 547.7),
            vec2(-1717.0, 546.3),
            vec2(-1709.5, 545.6),
            vec2(-1699.0, 543.5),
            vec2(-1695.7, 551.9),
            vec2(-1685.2, 580.7),
        ],
        0.3,
    ),
    // West of the round lawn, and at its north-east.
    (&[vec2(-1771.9, 546.8), vec2(-1772.0, 552.0), vec2(-1771.0, 557.6)], 0.4),
    (&[vec2(-1755.3, 542.1), vec2(-1756.4, 544.2)], 0.4),
    // Beside the steps to the apse.
    (&[vec2(-1770.6, 570.0), vec2(-1771.2, 573.6)], 0.4),
    (&[vec2(-1768.2, 570.6), vec2(-1768.7, 574.2)], 0.4),
    // Below the lower ring.
    (
        &[
            vec2(-1756.0, 575.0),
            vec2(-1751.8, 572.8),
            vec2(-1744.0, 572.0),
            vec2(-1739.4, 572.5),
            vec2(-1735.2, 574.3),
            vec2(-1731.0, 578.4),
            vec2(-1727.9, 582.8),
        ],
        0.15,
    ),
    // At the south-west, round the small terrace.
    (
        &[
            vec2(-1760.4, 604.0),
            vec2(-1757.0, 611.4),
            vec2(-1754.4, 616.9),
            vec2(-1757.0, 620.4),
        ],
        0.55,
    ),
    (
        &[
            vec2(-1755.0, 624.4),
            vec2(-1748.0, 623.5),
            vec2(-1744.0, 622.6),
            vec2(-1739.6, 620.9),
            vec2(-1736.9, 619.3),
        ],
        0.45,
    ),
];

/// The seats before the pavilion, by how far each is from its middle.
const SEATS: [f32; 4] = [7.15, 8.35, 9.55, 10.75];

pub fn seats() -> Vec<Vec<Vec2>> {
    let point = |r: f32, i: usize| PAVILION + Vec2::from_angle((22.0 + i as f32 * 7.3_f32).to_radians()) * r;
    SEATS.iter().map(|&r| (0..=10).map(|i| point(r, i)).collect()).collect()
}

/// Rows of clipped shrubs below two of the walls at the corner.
pub fn shrubs() -> impl Iterator<Item = Vec2> {
    [(4, 1.0, 1.0), (6, -1.0, 1.0), (6, 1.0, 1.0), (7, 1.0, 1.0)]
        .into_iter()
        .flat_map(|(wall, side, every)| {
            pieces(WALLS[wall].0, every)
                .into_iter()
                .map(move |(a, b)| (a + b) / 2.0 + (b - a).normalize().perp() * side * 0.85)
        })
}

/// The lowest and the highest ground beside a piece of a wall.
fn sides(a: Vec2, b: Vec2) -> [f32; 2] {
    let side = (b - a).normalize().perp() * 0.7;
    let heights = [a + side, a - side, b + side, b - side].map(map::ground);
    [
        heights.iter().copied().fold(f32::MAX, f32::min),
        heights.iter().copied().fold(f32::MIN, f32::max),
    ]
}

/// The steps follow the ground, so a player who walks on it walks on them.
fn flight(s: &mut Scene, from: Vec2, to: Vec2, wide: f32) {
    let rise = (map::ground(to) - map::ground(from)).abs();
    let count = (rise / 0.15).round().max(2.0) as usize;
    let along = (to - from).normalize();
    let deep = from.distance(to) / count as f32;
    for i in 0..count {
        let p = from + along * (i as f32 + 0.5) * deep;
        s.tinted(if i % 2 == 0 { 0xb9b2a4 } else { 0xaaa394 }, |batch| {
            batch.block(
                up(p, -0.12),
                Vec3::new(-along.y, 0.0, along.x),
                Vec3::new(wide, 0.42, deep),
            )
        });
    }
}

pub fn draw(s: &mut Scene) {
    for (line, high) in WALLS {
        for (a, b) in pieces(line, 1.2) {
            let [low, top] = sides(a, b);
            let along = (b - a).normalize();
            let level = Vec3::new(along.x, 0.0, along.y);
            let (middle, top) = ((a + b) / 2.0, top + high);
            let long = a.distance(b);
            s.tinted(0x8b8579, |batch| {
                batch.block(
                    Vec3::new(middle.x, (low - 0.4 + top) / 2.0, middle.y),
                    level,
                    Vec3::new(long + 0.1, top - low + 0.4, 0.38),
                )
            });
            // Courses of rough stone on both faces.
            let rows = ((top - low) / 0.2).floor() as usize;
            for (row, side) in (0..rows).flat_map(|row| [(row, -1.0), (row, 1.0)]) {
                for k in 0..3 {
                    let p = middle
                        + along * ((k as f32 - 1.0) * long / 3.0 + (s.random() - 0.5) * 0.08)
                        + along.perp() * side * 0.185;
                    let rgb = [0x9a9386, 0x7f786c, 0xa79f90, 0x8f8576][(s.random() * 4.0) as usize % 4];
                    s.tinted(rgb, |batch| {
                        batch.block(
                            Vec3::new(p.x, top - 0.11 - row as f32 * 0.2, p.y),
                            level,
                            Vec3::new(long / 3.0 - 0.04, 0.17, 0.05),
                        )
                    });
                }
            }
            s.tinted(0xbdb6a7, |batch| {
                batch.block(
                    Vec3::new(middle.x, top + 0.04, middle.y),
                    level,
                    Vec3::new(long + 0.12, 0.08, 0.5),
                )
            });
        }
    }
    for line in seats() {
        for w in line.windows(2) {
            let (middle, along) = ((w[0] + w[1]) / 2.0, (w[1] - w[0]).normalize());
            let level = Vec3::new(along.x, 0.0, along.y);
            s.tinted(0xb7b1a5, |batch| {
                batch.block(
                    up(middle, 0.12),
                    level,
                    Vec3::new(w[0].distance(w[1]) + 0.1, 0.62, 0.42),
                )
            });
        }
    }
    flight(s, vec2(-1765.75, 525.6), NORTH_STEPS[1], 1.8);
    flight(s, vec2(-1769.5, 570.8), vec2(-1769.8, 574.4), 1.7);
    for i in 1..4 {
        let along = (CORNER_WALK[i + 1] - CORNER_WALK[i - 1]).normalize();
        flight(s, CORNER_WALK[i] - along * 0.9, CORNER_WALK[i] + along * 0.9, 3.6);
    }
    for p in shrubs() {
        shrub(s, p, 0.36, Mat::DarkLeaf);
    }
}
