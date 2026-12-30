//! The two low slopes of the roof, the stepped parapets on the north and west sides, and what stands up there.

use super::*;

const SHEET: Ink = C(0x77756f);
const PATCH: Ink = C(0xb8ab92);
/// Where the ridge is, its height, and the height of the roof over the south and north walls.
const RIDGE: [f32; 2] = [2.2, 1.5];
const LOW: [f32; 2] = [1.02, 1.12];
/// How far the eaves reach out.
const OVER: f32 = 0.42;

fn height(u: f32) -> f32 {
    if u > RIDGE[0] {
        RIDGE[1] + (LOW[1] - RIDGE[1]) * (u - RIDGE[0]) / (NORTH - RIDGE[0])
    } else {
        RIDGE[1] + (LOW[0] - RIDGE[1]) * (RIDGE[0] - u) / (RIDGE[0] - SOUTH)
    }
}

pub fn draw(s: &mut Scene) {
    let south = SOUTH - OVER;
    let at = |u: f32, v: f32| [u, height(u), v];
    SITE.slope(
        s,
        [SHEET, CREAM],
        &[
            at(south, -OVER),
            at(RIDGE[0], -OVER),
            at(RIDGE[0], WEST),
            at(south, WEST),
        ],
    );
    SITE.slope(
        s,
        [SHEET, CREAM],
        &[
            at(RIDGE[0], -OVER),
            at(NORTH, -OVER),
            at(NORTH, CUT[0][1]),
            at(CUT[1][0], WEST),
            at(RIDGE[0], WEST),
        ],
    );
    // The brick between the walls and the slopes.
    let shape = [
        [SOUTH, EAVES - 0.02],
        [SOUTH, height(SOUTH) - 0.05],
        [RIDGE[0], RIDGE[1] - 0.05],
        [NORTH, height(NORTH) - 0.05],
        [NORTH, EAVES - 0.02],
    ];
    let front = SITE.facing(0.0);
    poly(s, BRICK, front, &shape, 0.0);
    // The board along the eaves, and the ends of the beams under them.
    for (a, b) in [(south, RIDGE[0]), (RIDGE[0], NORTH)] {
        bar(
            s,
            CREAM,
            front,
            [a, height(a) - 0.1],
            [b, height(b) - 0.1],
            0.22,
            [OVER, OVER + 0.04],
        );
    }
    slab(
        s,
        CREAM,
        SITE.left(south),
        [-WEST, OVER],
        [height(south) - 0.21, height(south) + 0.01],
        [0.0, 0.04],
    );
    for u in [-10.2, -8.49, -5.1, -1.7, 1.69, 5.08, 8.47] {
        SITE.cuboid(
            s,
            CREAM,
            [u - 0.07, u + 0.07],
            [height(u) - 0.25, height(u) - 0.07],
            [-OVER + 0.02, -0.12],
        );
    }
    parapets(s);
    // Pale strips of sealant over the joints of the roofing.
    for i in 0..22 {
        let u = -11.2 + i as f32 * 1.05;
        let y = height(u) + 0.02;
        if (u - 2.1).abs() > 1.5 {
            SITE.cuboid(s, PATCH, [u - 0.07, u + 0.07], [y - 0.03, y], [0.5, 13.3]);
        }
        if u < -4.6 {
            SITE.cuboid(s, PATCH, [u - 0.07, u + 0.07], [y - 0.03, y], [14.6, 30.2]);
        }
    }
    SITE.cuboid(s, M(Mat::PaintGrey), [0.8, 3.4], [1.3, 2.15], [9.0, 12.0]);
    SITE.cuboid(s, M(Mat::Charcoal), [1.1, 3.1], [2.15, 2.18], [9.4, 11.6]);
    SITE.chimney(s, BRICK, [-4.15, 27.7], [0.4, 0.4], [1.0, 2.0]);
    for [u, v, r] in [
        [-1.45, 21.4, 1.35],
        [-1.45, 17.4, 1.35],
        [2.5, 27.2, 0.55],
        [3.4, 25.6, 0.4],
        [-0.9, 28.0, 0.45],
        [-0.9, 26.3, 0.45],
    ] {
        SITE.cuboid(
            s,
            M(Mat::Steel),
            [u - 0.05, u + 0.05],
            [1.2, 1.5 + r * 0.75],
            [v - 0.05, v + 0.05],
        );
        outside::dish(s, SITE.p3(u, 1.55 + r * 0.75, v), r);
    }
}

fn parapets(s: &mut Scene) {
    // North: from the corner of Fifth Street, a step up, and another at the west half.
    for ([a, b], top) in [([0.0, 2.4], 1.85), ([2.4, 15.9], 2.85), ([15.9, CUT[0][1]], 3.05)] {
        wall(s, [NORTH - 0.35, a, NORTH, b], top);
        slab(
            s,
            BRICK,
            SITE.right(NORTH),
            [a + 0.02, b - 0.02],
            [1.25, 1.4],
            [0.0, 0.09],
        );
    }
    for (v, y) in [(0.25, [1.94, 2.35]), (2.65, [2.94, 3.3])] {
        SITE.cuboid(s, CREAM, [NORTH - 0.42, NORTH + 0.07], y, [v - 0.25, v + 0.25]);
    }
    // Along the cut corner.
    let (f, half) = SITE.between(CUT[0], CUT[1]);
    let line = [-half, half];
    slab(s, BRICK, f, line, [EAVES - 0.02, 3.05], [-0.35, 0.0]);
    slab(s, CREAM, f, line, [3.05, 3.15], [-0.4, 0.05]);
    // West: down in steps towards Poplar Street.
    for ([a, b], top) in [([4.6, CUT[1][0]], 2.9), ([-3.3, 4.6], 2.5), ([SOUTH, -3.3], 2.15)] {
        wall(s, [a, WEST - 0.35, b, WEST], top);
    }
}

/// A parapet over the plan `[u0, v0, u1, v1]`, with a pale coping.
fn wall(s: &mut Scene, [a, b, c, d]: [f32; 4], top: f32) {
    SITE.cuboid(s, BRICK, [a, c], [EAVES - 0.02, top], [b, d]);
    SITE.cuboid(s, CREAM, [a - 0.05, c + 0.05], [top, top + 0.09], [b, d]);
}
