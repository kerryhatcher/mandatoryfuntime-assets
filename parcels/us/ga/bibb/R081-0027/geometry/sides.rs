//! The other sides, the roofs, and the porch at the back.

use super::*;

/// The posts of the back porch, in `u` and `v`.
pub const POSTS: [[f32; 2]; 4] = [[19.5, 27.6], [24.6, 27.6], [19.5, 30.2], [24.6, 30.2]];
const MEMBRANE: Ink = C(0xc9c4b8);
const DECK: Ink = C(0x4b4f52);

pub fn draw(s: &mut Scene) {
    boulevard(s);
    back(s);
    roofs(s);
    porch(s);
}

fn boulevard(s: &mut Scene) {
    let f = SITE.left(0.0);
    let at: Vec<f32> = (0..7).map(|i| -2.7 - 4.1 * i as f32).collect();
    let upper: Vec<_> = [[-0.78, 2.05], [3.55, 6.2]]
        .iter()
        .flat_map(|&y| at.iter().map(move |&u| Gap::new(u, 0.61, y, 0.24)))
        .collect();
    let lower: Vec<_> = at.iter().map(|&u| Gap::new(u, 0.61, [-4.3, -2.1], 0.2)).collect();
    let windows: Vec<_> = lower.iter().chain(&upper).copied().collect();
    windowed(s, f, [-DEEP, 0.0], [FOOT, 7.5], &windows, &[]);
    brickwork(s, BRICK, f, [-DEEP, 0.0], [7.5, 8.8], 0.3, &[]);
    slab(s, DARK_BRICK, f, [-DEEP, 0.0], [-1.22, -1.08], [0.0, 0.03]);
    // The cornice turns the corner and stops.
    cornice(
        s,
        f,
        [-1.3, 0.55],
        &Cornice {
            y: [7.5, 8.94],
            out: 0.58,
            board: CREAM,
            shelf: TEAL,
            brackets: None,
            teeth: None,
        },
    );
    slab(s, DARK_BRICK, f, [-DEEP, -1.4], [8.76, 8.9], [-0.32, 0.05]);
}

fn back(s: &mut Scene) {
    let rows = |at: &[f32]| -> Vec<Gap> {
        [[-4.2, -2.2], [-0.6, 1.8], [3.4, 5.6]]
            .iter()
            .flat_map(|&y| at.iter().map(move |&u| Gap::new(u, 0.55, y, 0.2)))
            .collect()
    };
    let f = SITE.behind(DEEP);
    windowed(s, f, [-A, 0.0], [FOOT, 6.85], &rows(&[-14.6, -11.0, -7.4, -3.8]), &[]);
    // The roof drains this way, so the wall's top rises to the east.
    prism(
        s,
        BRICK,
        f,
        &[[-A, 6.85], [0.0, 6.85], [0.0, 8.6], [-A, 6.95]],
        [-0.3, 0.0],
    );
    slab(s, CREAM, f, [-A + 0.4, -0.4], [6.62, 6.78], [0.0, 0.16]);
    let f = SITE.right(A);
    brickwork(s, BRICK, f, [SHORT, DEEP], [FOOT, 8.9], 0.3, &[]);
    let f = SITE.behind(SHORT);
    let door = Gap::new(-22.1, 0.95, [-5.6, -2.9], 0.0);
    windowed(s, f, [-C_END, -A], [FOOT, 6.8], &rows(&[-30.6, -27.6, -18.3]), &[door]);
    bay(
        s,
        f,
        [[-23.05, -0.1], [-21.15, -0.1]],
        Levels {
            foot: -5.3,
            sill: -4.5,
            bar: -2.9,
            head: -2.9,
        },
        front::PAINTS,
        Bay::Pair,
    );
    slab(s, CREAM, f, [-C_END, -24.9], [6.6, 6.76], [0.0, 0.16]);
    // A gable over the way up to the roof.
    let gable = [[-24.8, 6.8], [-19.4, 6.8], [-19.4, 7.9], [-22.1, 9.3], [-24.8, 7.9]];
    prism(s, C(0xb9b2a4), f, &gable, [-1.5, 0.02]);
    poly(
        s,
        C(0xb9b2a4),
        SITE.facing(SHORT - 1.5),
        &gable.map(|[u, y]| [-u, y]),
        0.0,
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            CREAM,
            f,
            [-22.1 + side * 2.9, 7.82],
            [-22.1, 9.38],
            0.14,
            [-1.6, 0.2],
        );
    }
    // The blind wall over the lower shops to the west.
    let f = SITE.right(C_END);
    brickwork(s, BRICK, f, [0.0, SHORT], [FOOT, 8.6], 0.3, &[]);
}

fn roofs(s: &mut Scene) {
    let e = 0.28;
    let (a, west) = (A - 0.1, C_END - e);
    // The corner part falls to its south-west corner, in two planes.
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[[e, 8.65, e], [e, 8.55, DEEP - 0.1], [a, 6.9, DEEP - 0.1]],
    );
    SITE.slope(s, [MEMBRANE; 2], &[[e, 8.65, e], [a, 6.9, DEEP - 0.1], [a, 8.65, e]]);
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[
            [a + 0.3, 8.65, e],
            [a + 0.3, 6.8, SHORT + 0.02],
            [west, 6.8, SHORT + 0.02],
            [west, 8.65, e],
        ],
    );
    // The parapets between and round them.
    SITE.cuboid(s, BRICK, [A - 0.12, A + 0.24], [6.2, 8.9], [0.34, SHORT - 0.02]);
    SITE.cuboid(s, BRICK, [A - 0.3, A - 0.01], [6.2, 8.88], [SHORT, DEEP - 0.02]);
    SITE.cuboid(s, DARK_BRICK, [C_END - 0.32, C_END + 0.03], [8.6, 8.72], [0.1, SHORT]);
    // Boxes, a fan, a machine, a skylight and a chimney.
    for (u, y, v, ink) in [
        ([10.7, 13.1], [7.0, 9.1], [15.3, 19.1], C(0x5e3a35)),
        ([28.8, 32.0], [6.5, 8.2], [20.0, 22.4], C(0x5e3a35)),
        ([5.0, 7.0], [7.8, 9.9], [16.4, 20.4], C(0xa9a79f)),
        ([19.2, 21.3], [7.6, 10.6], [18.6, 21.7], C(0x8d8f8f)),
        ([18.0, 23.2], [7.3, 9.2], [8.9, 15.4], C(0xb9b7ae)),
        ([9.35, 10.25], [7.6, 10.7], [10.6, 13.2], BRICK),
        ([15.6, 16.6], [6.9, 7.7], [23.2, 24.6], C(0x5e3a35)),
    ] {
        SITE.cuboid(s, ink, u, y, v);
    }
    SITE.cuboid(s, DARK_BRICK, [9.25, 10.35], [10.7, 10.85], [10.5, 13.3]);
    for i in 0..5 {
        let v = 9.05 + 1.27 * i as f32;
        SITE.cuboid(s, M(Mat::Glass), [18.15, 20.5], [9.2, 9.32], [v, v + 1.1]);
        SITE.cuboid(s, C(0xc4c8c9), [20.7, 23.05], [9.2, 9.36], [v, v + 1.1]);
    }
    let p = SITE.at(20.25, 20.15);
    drum(s, BLACK, [p.x, p.y], (10.6, 0.8), (10.72, 0.8), 14, 0.0);
}

fn porch(s: &mut Scene) {
    let post = C(0xcbc3b0);
    for [u, v] in POSTS {
        SITE.cuboid(s, post, [u - 0.1, u + 0.1], [FOOT, -1.0], [v - 0.1, v + 0.1]);
    }
    let (a, b, end) = (19.35, 24.75, 30.4);
    for u in [a, b] {
        SITE.cuboid(s, post, [u - 0.08, u + 0.08], [-1.0, -0.75], [SHORT, end]);
    }
    SITE.cuboid(s, post, [a, b], [-1.0, -0.75], [end - 0.2, end - 0.04]);
    let middle = (a + b) / 2.0;
    for (u, side) in [(a - 0.25, -1.0), (b + 0.25, 1.0)] {
        let foot = -0.72;
        SITE.slope(
            s,
            [DECK, post],
            &[
                [u, foot, SHORT + 0.02],
                [middle, 0.72, SHORT + 0.02],
                [middle, 0.72, end + 0.2],
                [u, foot, end + 0.2],
            ],
        );
        bar(
            s,
            post,
            SITE.behind(end + 0.12),
            [-u, foot],
            [-middle - side * 0.01, 0.7],
            0.12,
            [0.0, 0.1],
        );
    }
    poly(
        s,
        C(0xb9b2a4),
        SITE.behind(end),
        &[[-a, -0.76], [-b, -0.76], [-middle, 0.62]],
        0.0,
    );
}
