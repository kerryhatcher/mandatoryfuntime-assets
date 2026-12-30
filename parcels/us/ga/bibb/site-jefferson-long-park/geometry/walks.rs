//! The walks, the round places, the brick, and the avenue of trees.

use super::*;

/// The middles of the three round places, with the size of the brick and of the bed within it.
pub const RINGS: [(Vec2, f32, f32); 3] = [
    (vec2(-1796.9, 540.3), 3.7, 1.75),
    (vec2(-1727.1, 539.9), 5.3, 1.85),
    (vec2(-1759.4, 624.7), 3.9, 1.9),
];
/// The middle of the pavilion, and the reach of the brick round it.
pub const PAVILION: Vec2 = vec2(-1770.7, 538.9);
pub const APRON: f32 = 6.9;

const TO_PAVILION: &[Vec2] = &[vec2(-1793.4, 541.0), vec2(-1784.0, 542.0), vec2(-1773.4, 543.4)];
const UPPER_RING: &[Vec2] = &[
    vec2(-1773.2, 545.0),
    vec2(-1773.4, 552.0),
    vec2(-1772.4, 558.0),
    vec2(-1770.6, 564.0),
    vec2(-1768.2, 568.2),
    vec2(-1764.0, 571.2),
    vec2(-1758.0, 572.4),
    vec2(-1752.0, 571.4),
    vec2(-1746.6, 568.4),
    vec2(-1743.6, 564.4),
    vec2(-1742.4, 560.0),
    vec2(-1742.4, 555.0),
    vec2(-1744.0, 550.0),
    vec2(-1748.0, 545.8),
    vec2(-1753.0, 542.0),
    vec2(-1758.0, 539.8),
    vec2(-1764.0, 538.6),
];
pub const NORTH_STEPS: &[Vec2] = &[vec2(-1766.0, 524.4), vec2(-1765.2, 528.0)];
const NORTH: &[Vec2] = &[vec2(-1765.2, 528.0), vec2(-1764.5, 532.0), vec2(-1764.3, 538.6)];
const NORTH_ARC: &[Vec2] = &[
    vec2(-1759.0, 539.4),
    vec2(-1753.0, 537.4),
    vec2(-1748.0, 536.8),
    vec2(-1743.0, 536.5),
    vec2(-1738.0, 536.8),
    vec2(-1731.6, 538.0),
];
/// From the corner of Pursley and Craft Streets, down between the beds.
pub const CORNER_WALK: &[Vec2] = &[
    vec2(-1714.8, 512.8),
    vec2(-1716.4, 516.4),
    vec2(-1719.0, 521.9),
    vec2(-1721.9, 528.0),
    vec2(-1725.0, 535.0),
];
const EAST: &[Vec2] = &[
    vec2(-1722.0, 542.4),
    vec2(-1717.0, 543.5),
    vec2(-1711.0, 543.4),
    vec2(-1705.0, 542.4),
    vec2(-1698.6, 540.9),
];
const EAST_FORK: &[Vec2] = &[
    vec2(-1732.0, 550.4),
    vec2(-1727.0, 546.8),
    vec2(-1722.0, 544.6),
    vec2(-1717.0, 543.5),
];
const RING_FORK: &[Vec2] = &[vec2(-1729.6, 544.6), vec2(-1732.6, 550.6)];
const MIDDLE: &[Vec2] = &[
    vec2(-1732.6, 550.6),
    vec2(-1737.0, 550.9),
    vec2(-1741.0, 550.1),
    vec2(-1745.0, 547.9),
];
const DIAGONAL: &[Vec2] = &[
    vec2(-1732.6, 550.6),
    vec2(-1736.2, 557.4),
    vec2(-1740.0, 562.4),
    vec2(-1745.0, 567.2),
];
const LINK: &[Vec2] = &[
    vec2(-1734.0, 554.0),
    vec2(-1734.0, 562.4),
    vec2(-1733.7, 569.0),
    vec2(-1731.6, 575.0),
];
const LOWER_RING: &[Vec2] = &[
    vec2(-1766.0, 578.4),
    vec2(-1762.0, 576.4),
    vec2(-1756.5, 573.7),
    vec2(-1752.0, 571.4),
    vec2(-1744.0, 570.6),
    vec2(-1739.0, 571.2),
    vec2(-1734.5, 573.0),
    vec2(-1730.0, 577.4),
    vec2(-1726.5, 582.0),
    vec2(-1724.0, 587.5),
    vec2(-1722.7, 593.0),
    vec2(-1722.7, 599.0),
    vec2(-1723.7, 604.5),
    vec2(-1725.5, 609.5),
    vec2(-1728.5, 614.5),
    vec2(-1733.0, 619.5),
    vec2(-1739.0, 623.1),
    vec2(-1744.0, 624.7),
    vec2(-1750.0, 625.7),
    vec2(-1755.6, 625.9),
];
const APSE: &[Vec2] = &[
    vec2(-1778.6, 580.2),
    vec2(-1772.6, 577.0),
    vec2(-1769.8, 576.8),
    vec2(-1768.1, 579.4),
    vec2(-1768.8, 582.6),
    vec2(-1776.4, 585.6),
];
const APSE_STEPS: &[Vec2] = &[vec2(-1769.4, 569.6), vec2(-1770.0, 576.6)];
const GARDEN_WALK: &[Vec2] = &[vec2(-1697.0, 588.0), vec2(-1683.6, 583.3)];
const STEPPING: &[Vec2] = &[
    vec2(-1724.6, 585.2),
    vec2(-1720.0, 584.0),
    vec2(-1717.4, 582.4),
    vec2(-1714.6, 581.9),
    vec2(-1711.4, 582.8),
];
const PURSLEY: &[Vec2] = &[
    vec2(-1800.0, 535.1),
    vec2(-1768.0, 524.4),
    vec2(-1748.0, 518.6),
    vec2(-1720.0, 509.4),
];
const CRAFT: &[Vec2] = &[vec2(-1709.0, 512.6), vec2(-1698.7, 541.0), vec2(-1682.6, 583.6)];
const FIRST: &[Vec2] = &[
    vec2(-1803.0, 541.0),
    vec2(-1790.4, 571.0),
    vec2(-1782.0, 590.0),
    vec2(-1769.2, 619.0),
    vec2(-1762.7, 634.0),
];

/// Every walk, with how wide it is.
pub const ALL: [(&str, &[Vec2], f32); 19] = [
    ("walk to the pavilion", TO_PAVILION, 3.5),
    ("upper ring", UPPER_RING, 2.2),
    ("north steps", NORTH_STEPS, 1.8),
    ("north walk", NORTH, 1.8),
    ("north arc", NORTH_ARC, 2.0),
    ("walk from the corner", CORNER_WALK, 3.6),
    ("east walk", EAST, 2.2),
    ("fork to the east", EAST_FORK, 2.0),
    ("fork to the ring", RING_FORK, 1.9),
    ("middle walk", MIDDLE, 2.0),
    ("diagonal", DIAGONAL, 2.4),
    ("link", LINK, 1.8),
    ("lower ring", LOWER_RING, 1.9),
    ("apse", APSE, 1.9),
    ("steps to the apse", APSE_STEPS, 1.7),
    ("walk from the garden", GARDEN_WALK, 1.6),
    ("sidewalk on Pursley Street", PURSLEY, 1.7),
    ("sidewalk on Craft Street", CRAFT, 1.9),
    ("sidewalk on First Avenue", FIRST, 1.8),
];

/// The avenue, beside First Avenue: its middle line and width, and the first row of trees with the step between rows.
const AVENUE: [Vec2; 2] = [vec2(-1794.4, 547.4), vec2(-1764.5, 615.0)];
const AVENUE_WIDE: f32 = 9.6;
const ROWS: (f32, f32, usize) = (6.4, 6.55, 11);

/// The brick panels of the avenue, and the square of earth round each tree.
fn panels() -> impl Iterator<Item = (Vec2, Vec2)> {
    let along = (AVENUE[1] - AVENUE[0]).normalize();
    (0..ROWS.2).map(move |i| (AVENUE[0] + along * (ROWS.0 + ROWS.1 * i as f32), along))
}

/// The trees of the avenue, two in each row. The rows slope, since the east tree is nearer to Pursley Street.
pub fn avenue_trees() -> impl Iterator<Item = Vec2> {
    panels().flat_map(|(p, along)| [-1.0, 1.0].map(|side| p + along.perp() * side * 3.1))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &Model::band(AVENUE[0], AVENUE[1], AVENUE_WIDE), 1);
    for (p, along) in panels() {
        s.lay(
            tile,
            Mat::RedPaver,
            &Model::band(p - along * 1.5, p + along * 1.5, AVENUE_WIDE - 0.6),
            3,
        );
    }
    for (p, (_, along)) in avenue_trees().zip(panels().flat_map(|panel| [panel; 2])) {
        s.lay(
            tile,
            Mat::Mulch,
            &Model::band(p - along * 0.75, p + along * 0.75, 1.5),
            4,
        );
    }
    for (_, line, wide) in ALL {
        s.lay_path(tile, Mat::Concrete, line, wide, 2);
    }
    s.lay_path(tile, Mat::Cobble, STEPPING, 1.1, 1);
    // Brick beside the sidewalks, and at the corner.
    s.lay(
        tile,
        Mat::RedPaver,
        &Model::band(vec2(-1757.0, 523.4), vec2(-1720.6, 511.5), 1.9),
        3,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &[[-1711.0, 516.4], [-1703.6, 540.2], [-1700.8, 539.6], [-1709.4, 516.0]],
        3,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [-1720.4, 508.6],
            [-1713.0, 506.2],
            [-1709.4, 508.0],
            [-1708.4, 513.0],
            [-1709.4, 516.4],
            [-1713.4, 514.8],
            [-1717.6, 512.6],
        ],
        3,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &[
            [-1718.0, 510.2],
            [-1716.5, 512.4],
            [-1713.5, 514.0],
            [-1710.6, 513.6],
            [-1711.5, 510.0],
            [-1714.0, 509.0],
        ],
        4,
    );
    // The forecourt at First Avenue, and the pavings at the two ends of the avenue.
    s.lay(
        tile,
        Mat::RedPaver,
        &[
            [-1803.6, 540.4],
            [-1801.0, 544.0],
            [-1797.0, 544.6],
            [-1797.0, 536.4],
            [-1800.6, 536.4],
            [-1803.0, 538.4],
        ],
        3,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &[[-1764.8, 618.8], [-1762.6, 623.4], [-1758.2, 621.2], [-1760.2, 615.6]],
        2,
    );
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [-1757.4, 621.6],
            [-1755.6, 624.0],
            [-1750.6, 622.8],
            [-1751.6, 619.4],
            [-1754.0, 617.2],
        ],
        2,
    );
    for (at, brick, bed) in RINGS {
        s.lay(tile, Mat::Concrete, &round(at, brick + 0.18, 40), 4);
        s.lay(tile, Mat::RedPaver, &round(at, brick, 40), 5);
        s.lay(tile, Mat::Concrete, &round(at, bed + 0.15, 32), 6);
        s.lay(tile, Mat::Mulch, &round(at, bed, 32), 7);
    }
    s.lay(
        tile,
        Mat::RedPaver,
        &[[-1779.6, 582.0], [-1778.2, 585.0], [-1773.4, 582.8], [-1774.4, 580.0]],
        3,
    );
    s.lay(tile, Mat::Mulch, &round(vec2(-1772.0, 580.2), 1.7, 20), 4);
    // The brick in front of the pavilion, and its floor.
    let rim = (0..=20).map(|i| PAVILION + Vec2::from_angle((-4.0 + i as f32 * 5.4_f32).to_radians()) * APRON);
    let apron: Vec<[f32; 2]> = rim.chain([PAVILION]).map(Into::into).collect();
    s.lay(tile, Mat::RedPaver, &apron, 3);
    s.lay(tile, Mat::Concrete, &round(PAVILION, features::EAVE - 0.3, 8), 4);
    // Beds of mulch: between the walls at the corner, by the east walk, below Pursley Street, and in the lawns.
    let beds: [&[[f32; 2]]; 9] = [
        &[
            [-1725.8, 513.4],
            [-1720.3, 511.6],
            [-1720.0, 512.6],
            [-1718.2, 515.4],
            [-1721.0, 520.2],
            [-1723.0, 519.0],
            [-1725.2, 516.2],
        ],
        &[
            [-1732.0, 516.6],
            [-1726.4, 514.4],
            [-1725.4, 516.6],
            [-1723.2, 519.4],
            [-1721.0, 520.9],
            [-1723.6, 526.2],
            [-1728.0, 522.7],
            [-1730.6, 519.8],
        ],
        &[
            [-1714.6, 516.6],
            [-1711.2, 516.4],
            [-1709.4, 522.2],
            [-1713.0, 522.8],
            [-1717.2, 522.2],
        ],
        &[
            [-1717.3, 522.7],
            [-1713.0, 523.2],
            [-1709.2, 522.7],
            [-1707.4, 528.8],
            [-1711.5, 529.2],
            [-1716.0, 529.0],
            [-1720.0, 528.2],
        ],
        &[
            [-1721.4, 547.5],
            [-1717.0, 546.1],
            [-1709.5, 545.3],
            [-1699.6, 543.3],
            [-1702.5, 543.0],
            [-1710.0, 544.5],
            [-1717.0, 544.9],
            [-1721.7, 545.8],
        ],
        &[
            [-1790.2, 536.4],
            [-1784.0, 532.2],
            [-1769.4, 527.6],
            [-1766.4, 529.0],
            [-1766.6, 532.0],
            [-1769.4, 533.4],
            [-1775.0, 533.6],
            [-1779.6, 537.0],
            [-1786.0, 538.6],
            [-1789.8, 537.8],
        ],
        &[
            [-1723.2, 554.0],
            [-1722.6, 551.4],
            [-1720.0, 550.4],
            [-1717.8, 551.6],
            [-1716.8, 554.0],
            [-1717.8, 556.4],
            [-1720.4, 557.3],
            [-1722.6, 556.2],
        ],
        &[
            [-1717.5, 565.0],
            [-1716.0, 563.5],
            [-1712.6, 563.3],
            [-1711.3, 569.0],
            [-1709.0, 572.0],
            [-1709.3, 575.0],
            [-1712.0, 578.0],
            [-1713.8, 577.0],
            [-1715.0, 571.0],
            [-1717.5, 568.0],
        ],
        &[
            [-1768.4, 570.4],
            [-1764.4, 572.4],
            [-1760.4, 573.5],
            [-1762.6, 575.0],
            [-1766.8, 576.8],
            [-1768.8, 575.2],
        ],
    ];
    for bed in beds {
        s.lay(tile, Mat::Mulch, bed, 1);
    }
}
