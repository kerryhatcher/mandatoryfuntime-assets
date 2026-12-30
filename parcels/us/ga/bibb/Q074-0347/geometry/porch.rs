//! The porch round the corner, on lattice, with carved posts, and its stair.

use super::*;

pub const FRONT: [f32; 4] = [5.5, 0.1, 16.0, 2.5];
pub const SIDE: [f32; 4] = [13.0, 2.5, 16.0, 7.5];
/// The middle of the stair, and where it begins.
pub const STEPS: f32 = 6.75;
pub const FOOT_OF_STEPS: f32 = -3.3;

const POSTS: [[f32; 2]; 5] = [[7.85, 0.35], [11.6, 0.35], [15.75, 0.35], [15.75, 2.9], [15.75, 5.2]];
const RAIL: [[f32; 2]; 3] = [[7.85, 0.35], [15.75, 0.35], [15.75, 7.45]];
pub const CEILING: f32 = 28.05;

pub fn build(m: &mut Model) {
    for plan in [FRONT, SIDE] {
        m.floor(SITE.plan(plan), FLOOR, 0.14, Mat::Slate, Mat::Cream);
    }
    for plan in [[5.5, 0.3, 15.8, 2.5], [13.0, 2.5, 15.8, 7.5]] {
        m.solid(Mat::Charcoal, SITE.plan(plan), FOOT, FLOOR - 0.14);
    }
    let foot = SITE.at(STEPS, FOOT_OF_STEPS);
    let head = SITE.at(STEPS, 0.1);
    let y = [map::ground(foot), FLOOR];
    steps(m, foot, head, 1.6, y, Mat::Cream);
    for u in [STEPS - 0.86, STEPS + 0.86] {
        handrail(m, SITE.at(u, FOOT_OF_STEPS), SITE.at(u, 0.1), y, Mat::Trim);
    }
}

/// A door with glass over it.
pub fn door(s: &mut Scene, f: Face, u: f32, half: f32, leaves: usize) {
    let top = FLOOR + 2.3;
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.16, u + half + 0.16],
        [FLOOR, top + 0.8],
        [0.0, 0.05],
    );
    slab(
        s,
        C(0x59656b),
        f,
        [u - half, u + half],
        [top + 0.08, top + 0.65],
        [0.0, 0.056],
    );
    slab(s, GREEN, f, [u - half, u + half], [FLOOR + 0.02, top], [0.0, 0.06]);
    let wide = 2.0 * half / leaves as f32;
    for i in 0..leaves {
        let a = u - half + wide * i as f32;
        for y in [[0.2, 0.9], [1.05, 2.1]] {
            slab(
                s,
                C(0x7ab09d),
                f,
                [a + 0.12, a + wide - 0.12],
                [FLOOR + y[0], FLOOR + y[1]],
                [0.0, 0.066],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*SITE;
    door(s, site.facing(2.5), 7.0, 0.65, 2);
    // The frame of the side door, which opens.
    let (f, [u, half, high]) = (site.facing(7.5), room::DOOR);
    for x in [u - half - 0.08, u + half + 0.08] {
        slab(
            s,
            TRIM,
            f,
            [x - 0.08, x + 0.08],
            [FLOOR, FLOOR + high + 0.8],
            [0.0, 0.05],
        );
    }
    slab(
        s,
        TRIM,
        f,
        [u - half, u + half],
        [FLOOR + high, FLOOR + high + 0.8],
        [0.0, 0.05],
    );
    slab(
        s,
        C(0x59656b),
        f,
        [u - half, u + half],
        [FLOOR + high + 0.08, FLOOR + high + 0.65],
        [0.0, 0.056],
    );
    for (f, u) in [
        (site.facing(2.5), 9.3),
        (site.facing(2.5), 11.6),
        (site.right(13.0), 5.2),
    ] {
        slab(s, TRIM, f, [u - 0.6, u + 0.6], [FLOOR + 0.25, FLOOR + 3.0], [0.0, 0.05]);
        slab(
            s,
            C(0x6b777d),
            f,
            [u - 0.45, u + 0.45],
            [FLOOR + 0.35, FLOOR + 1.58],
            [0.0, 0.057],
        );
        slab(
            s,
            C(0x6b777d),
            f,
            [u - 0.45, u + 0.45],
            [FLOOR + 1.64, FLOOR + 2.88],
            [0.0, 0.057],
        );
    }
    for &[u, v] in &POSTS {
        let mut part = |half: f32, y: [f32; 2]| site.cuboid(s, TRIM, [u - half, u + half], y, [v - half, v + half]);
        part(0.15, [FLOOR, FLOOR + 1.05]);
        part(0.11, [FLOOR + 1.05, CEILING - 0.65]);
        part(0.16, [CEILING - 0.65, CEILING - 0.55]);
        part(0.13, [CEILING - 0.55, CEILING - 0.35]);
        part(0.2, [CEILING - 0.35, CEILING - 0.27]);
        // The brackets at its head.
        site.cuboid(
            s,
            TRIM,
            [u - 0.42, u + 0.36_f32.min(16.0 - u)],
            [CEILING - 0.42, CEILING - 0.27],
            [v - 0.05, v + 0.05],
        );
    }
    for w in RAIL.windows(2) {
        balusters(s, TRIM, site, w, FLOOR);
    }
    // The beam with its small blocks, and the ceiling.
    let beam = [CEILING - 0.27, CEILING + 0.2];
    site.cuboid(s, TRIM, [5.5, 15.9], beam, [0.2, 0.5]);
    site.cuboid(s, TRIM, [15.6, 15.9], beam, [0.5, 7.5]);
    for i in 0..46 {
        let u = 5.7 + 0.22 * i as f32;
        slab(
            s,
            SHADE,
            site.facing(0.2),
            [u - 0.05, u + 0.05],
            [CEILING + 0.06, CEILING + 0.17],
            [0.0, 0.08],
        );
    }
    for i in 0..32 {
        let v = 0.45 + 0.22 * i as f32;
        slab(
            s,
            SHADE,
            site.right(15.9),
            [v - 0.05, v + 0.05],
            [CEILING + 0.06, CEILING + 0.17],
            [0.0, 0.08],
        );
    }
    let sky = C(0xdfe4e4);
    site.level(
        s,
        sky,
        &[[5.5, 0.5], [15.6, 0.5], [15.6, 2.5], [5.5, 2.5]],
        CEILING,
        false,
    );
    site.level(
        s,
        sky,
        &[[13.0, 2.5], [15.6, 2.5], [15.6, 7.5], [13.0, 7.5]],
        CEILING,
        false,
    );
    let (low, high) = (CEILING + 0.22, 29.0);
    site.slope(
        s,
        [ROOF, TRIM],
        &[
            [5.5, low, -0.15],
            [16.3, low, -0.15],
            [13.02, high, 2.48],
            [5.5, high, 2.48],
        ],
    );
    site.slope(
        s,
        [ROOF, TRIM],
        &[
            [16.3, low, -0.15],
            [16.3, low, 7.48],
            [13.02, high, 7.48],
            [13.02, high, 2.48],
        ],
    );
    slab(
        s,
        TRIM,
        site.facing(2.5),
        [5.5, 13.0],
        [high - 0.03, high + 0.2],
        [0.0, 0.06],
    );
    slab(
        s,
        TRIM,
        site.right(13.0),
        [2.5, 7.5],
        [high - 0.03, high + 0.2],
        [0.0, 0.06],
    );
    lattice(s, site.facing(0.3), [7.7, 15.8]);
    lattice(s, site.right(15.8), [0.3, 7.5]);
    for (u, v, size) in SHRUBS {
        shrub(s, site.at(u, v), size, Mat::DarkLeaf);
    }
}

/// The bushes before the porch and the bay: where they are, and how large.
const SHRUBS: [(f32, f32, f32); 8] = [
    (8.6, -1.0, 0.95),
    (10.0, -1.2, 0.9),
    (11.6, -1.1, 1.0),
    (13.2, -1.3, 1.05),
    (14.8, -1.0, 0.9),
    (0.9, -2.2, 0.55),
    (2.4, -2.4, 0.55),
    (4.0, -2.2, 0.55),
];

/// White strips that cross each other, over the dark under the porch.
fn lattice(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let [low, high] = [21.6, FLOOR - 0.2];
    let tall = high - low;
    let mut u = a - tall;
    while u < b {
        let at = |t: f32| [u + tall * t, low + tall * t];
        let (from, to) = (((a - u) / tall).max(0.0), ((b - u) / tall).min(1.0));
        if to > from {
            let (p, q) = (at(from), at(to));
            bar(s, TRIM, f, p, q, 0.045, [0.004, 0.012]);
            bar(
                s,
                TRIM,
                f,
                [a + b - p[0], p[1]],
                [a + b - q[0], q[1]],
                0.045,
                [0.014, 0.02],
            );
        }
        u += 0.2;
    }
    for x in [a + 0.07, (a + b) / 2.0, b - 0.07] {
        slab(s, TRIM, f, [x - 0.07, x + 0.07], [FOOT, high], [0.0, 0.03]);
    }
    slab(s, TRIM, f, [a, b], [high, FLOOR - 0.01], [0.0, 0.035]);
}
