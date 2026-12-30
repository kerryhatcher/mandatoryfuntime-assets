//! The roofs, and the ceilings. Places are `[u, v]`.

use super::super::joseph_league_house::{Cover, shingles};
use super::*;
use plan::{AGAIN, BAY, CUT};

/// A slope: its eave from one end to the other, and its ridge from the other to the one, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

/// The point where the roof of the front meets that of the wings.
const PEAK: [f32; 3] = [5.2, 74.75, 6.1];

fn slopes() -> Vec<(Slope, [bool; 2])> {
    let near = [PEAK[0] - 0.01, PEAK[1], PEAK[2]];
    let (no, yes) = ([false; 2], [true; 2]);
    vec![
        // Over the wings, with the low roof behind that goes on from the ridge.
        (
            [
                [-0.4, 71.7, 4.45],
                [12.16, 71.7, 4.45],
                [12.16, 73.7, 7.35],
                [-0.4, 73.7, 7.35],
            ],
            yes,
        ),
        (
            [
                [12.16, 72.62, 8.9],
                [-0.4, 72.62, 8.9],
                [-0.4, 73.7, 7.35],
                [12.16, 73.7, 7.35],
            ],
            yes,
        ),
        (
            [
                [12.16, 72.36, 10.0],
                [-0.4, 72.36, 10.0],
                [-0.4, 72.62, 8.9],
                [12.16, 72.62, 8.9],
            ],
            yes,
        ),
        (
            [
                [11.55, 71.15, 15.2],
                [0.58, 71.15, 15.2],
                [0.58, 72.36, 10.0],
                [11.55, 72.36, 10.0],
            ],
            yes,
        ),
        // The gable of the front.
        (
            [
                [3.75, 71.75, 6.3],
                [3.75, 71.75, -0.75],
                [6.8, 73.95, -0.75],
                [6.8, 73.95, 6.3],
            ],
            [false, true],
        ),
        (
            [
                [9.85, 71.75, -0.75],
                [9.85, 71.75, 6.3],
                [6.8, 73.95, 6.3],
                [6.8, 73.95, -0.75],
            ],
            [true, false],
        ),
        // The hip over the sleeping porch and the bath, up to the peak, and the peak's other sides.
        (
            [
                [0.5, 70.75, -0.35],
                [3.98, 70.75, -0.35],
                [3.98, 71.3, 0.53],
                [1.14, 71.3, 0.53],
            ],
            no,
        ),
        ([[1.14, 71.3, 0.53], [5.2, 71.3, 0.53], PEAK, near], no),
        ([[0.5, 70.75, 4.6], [0.5, 70.75, -0.35], near, PEAK], no),
        ([[7.5, 72.8, 3.6], [7.5, 72.8, 8.6], PEAK, near], no),
        ([[7.5, 72.8, 8.6], [2.9, 72.8, 8.6], near, PEAK], no),
        ([[2.9, 72.8, 8.6], [2.9, 72.8, 5.4], near, PEAK], no),
        // The wing behind, which goes on a little beside the high part, and the low roof in the corner.
        (
            [
                [0.0, 68.15, 14.86],
                [0.0, 68.15, 12.0],
                [0.92, 68.49, 12.0],
                [0.92, 68.49, 14.86],
            ],
            [false, true],
        ),
        (
            [
                [0.0, 68.15, 22.5],
                [0.0, 68.15, 14.86],
                [3.1, 69.3, 14.86],
                [3.1, 69.3, 22.5],
            ],
            [true, false],
        ),
        (
            [
                [8.0, 67.25, 14.86],
                [8.0, 67.25, 22.5],
                [3.1, 69.3, 22.5],
                [3.1, 69.3, 14.86],
            ],
            [false, true],
        ),
        (
            [
                [11.95, 67.3, 17.8],
                [5.0, 67.3, 17.8],
                [5.0, 68.25, 14.86],
                [11.95, 68.25, 14.86],
            ],
            [true, false],
        ),
        // The porch, round the cut corner.
        (
            [
                [0.93, 67.5, -2.95],
                [9.35, 67.5, -2.95],
                [8.45, 68.4, 0.02],
                [0.93, 68.4, 0.02],
            ],
            no,
        ),
        (
            [
                [0.35, 67.5, -2.95],
                [0.93, 67.5, -2.95],
                [0.93, 68.1, -0.98],
                [0.925, 68.1, -0.98],
            ],
            no,
        ),
        (
            [
                [0.35, 67.5, 2.9],
                [0.35, 67.5, -2.95],
                [0.93, 68.1, -0.98],
                [0.93, 68.1, 2.9],
            ],
            [true, false],
        ),
        (
            [
                [9.35, 67.5, -2.95],
                [11.6, 67.5, -0.7],
                [9.6, 68.4, 1.2],
                [8.45, 68.4, 0.02],
            ],
            no,
        ),
        (
            [
                [11.6, 67.5, -0.7],
                [11.6, 67.5, 4.88],
                [9.55, 68.4, 4.88],
                [9.6, 68.4, 1.2],
            ],
            no,
        ),
    ]
}

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([4.0, -0.3, 9.6, 5.0]), 72.9),
        (area([0.6, -0.3, 4.0, 4.85]), 72.2),
        (area([0.0, 4.85, 11.76, 9.63]), 73.0),
        (area([0.93, 9.63, 11.2, 14.83]), 71.8),
        (area([0.1, 14.83, 5.2, 22.4]), 68.8),
        (area([5.2, 14.83, 7.9, 22.4]), 67.8),
        (area([7.9, 14.83, 11.9, 17.7]), 67.8),
        (area([0.4, -2.9, 9.3, -0.3]), 67.9),
        (area([9.6, -0.7, 11.5, 4.85]), 67.9),
    ]
}

const COVER: Cover = Cover {
    inks: [C(0x453f41), C(0x4c4648), C(0x3f3a3c), C(0x534b4c)],
    line: C(0x2b2729),
    soffit: WHITE,
    fascia: WHITE,
};

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(3776);
    for (slope, ends) in slopes() {
        shingles(s, slope.map(|[u, y, v]| SITE.p3(u, y, v)), &COVER, ends, &mut dice);
    }
    let ink = C(0x3b3638);
    for (a, b) in [
        ([-0.4, 73.7, 7.35], [12.16, 73.7, 7.35]),
        ([6.8, 73.95, -0.75], [6.8, 73.95, 5.5]),
        ([0.5, 70.75, -0.35], PEAK),
        ([3.1, 69.3, 14.9], [3.1, 69.3, 22.5]),
        ([0.35, 67.5, -2.95], [0.93, 68.1, -0.98]),
        ([9.35, 67.5, -2.95], [8.45, 68.4, 0.0]),
        ([11.6, 67.5, -0.7], [9.6, 68.4, 1.2]),
    ] {
        beam(
            s,
            ink,
            SITE.p3(a[0], a[1] + 0.02, a[2]),
            SITE.p3(b[0], b[1] + 0.02, b[2]),
            [0.2, 0.035],
        );
    }
    // Pipes for air over the low roof.
    for (u, v, y) in [
        (2.3, 10.6, 72.6),
        (4.6, 10.6, 72.6),
        (8.1, 10.6, 72.6),
        (3.6, 17.5, 69.4),
    ] {
        drum(s, ink, at(u, v).to_array(), (y - 0.6, 0.05), (y, 0.05), 8, 0.0);
    }
    ceilings(s);
}

/// The ceilings of the rooms: their insides, their height, and whether they have a moulding.
const ROOMS: [([f32; 4], f32, bool); 21] = [
    ([1.09, 2.58, 4.02, 4.85], CEIL, false),
    ([0.16, 4.97, 4.76, 9.51], CEIL, false),
    ([4.76, AGAIN[1] + 0.07, 6.72, 9.51], CEIL, false),
    ([6.84, 4.97, 11.6, 9.51], CEIL, true),
    ([1.09, 9.63, 5.08, 14.71], CEIL, true),
    ([5.2, 9.63, 6.72, 14.71], CEIL, false),
    ([6.84, 9.63, 11.04, 14.71], CEIL, false),
    ([BAY[0] + 0.16, BAY[1] + 0.16, 1.05, BAY[3] - 0.16], 67.36, false),
    ([0.61, 14.83, 5.08, 21.94], LOW, false),
    ([5.2, 14.83, 7.2, 17.74], LOW, false),
    ([7.32, 14.83, 9.18, 17.24], LOW, false),
    ([9.3, 14.83, 11.44, 17.24], LOW, false),
    ([1.09, 2.58, 3.9, 4.85], 70.93, false),
    ([0.16, 4.97, 3.48, 9.51], HIGH, false),
    ([3.6, 4.97, 4.75, 9.51], HIGH, false),
    ([4.87, 4.97, 6.72, 9.51], HIGH, false),
    ([6.84, 4.97, 11.6, 9.51], HIGH, true),
    ([1.09, 9.63, 5.03, 14.67], BACK, false),
    ([5.15, 9.63, 6.72, 14.67], BACK, false),
    ([6.84, 10.35, 11.04, 14.67], BACK, false),
    ([6.84, 9.63, 11.04, 10.23], BACK, false),
];

fn ceilings(s: &mut Scene) {
    for ([u0, v0, u1, v1], y, rich) in ROOMS {
        let d = 0.03;
        SITE.level(
            s,
            PLASTER,
            &[[u0 - d, v0 - d], [u1 + d, v0 - d], [u1 + d, v1 + d], [u0 - d, v1 + d]],
            y - 0.004,
            false,
        );
        if !rich {
            continue;
        }
        for (f, [a, b]) in [
            (SITE.behind(v0), [-u1, -u0]),
            (SITE.facing(v1), [u0, u1]),
            (SITE.right(u0), [v0, v1]),
            (SITE.left(u1), [-v1, -v0]),
        ] {
            for (low, high, out) in [(0.14, 0.07, 0.048), (0.07, 0.004, 0.1)] {
                slab(s, WHITE, f, [a, b], [y - low, y - high], [-0.01, out]);
            }
        }
    }
    for y in [CEIL, HIGH] {
        SITE.level(s, PLASTER, &CUT, y - 0.004, false);
    }
    // Over the well of the stair, below: the wall between it and the front room goes up to the next floor.
    cube_on(s, WHITE, [4.875, 4.95, 6.715, 4.985], [CEIL - 0.02, UPPER + 0.02]);
}
