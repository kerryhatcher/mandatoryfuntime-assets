//! The tall part's front, and the shop fronts along the pavement.

use super::*;

const PAINTS: Coat = Coat {
    post: CREAM,
    frame: OLIVE,
    field: CREAM,
    line: MAROON,
    rim: MAROON,
    glass: C(0x56625f),
};
const LEVELS: Levels = Levels {
    foot: -5.42,
    sill: -4.42,
    bar: -2.7,
    head: -1.92,
};
/// How far the doors of two of the shops stand back.
const RECESS: f32 = 1.05;
pub const LANTERNS: [f32; 4] = [9.35, 17.0, 24.7, 31.98];

/// The floors of those two doorways.
pub const DOORWAYS: [&[[f32; 2]]; 2] = [
    &[[11.8, -0.02], [15.6, -0.02], [15.3, 1.2], [13.5, 1.2]],
    &[[19.05, -0.02], [23.05, -0.02], [22.55, 1.2], [20.75, 1.2]],
];

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    tall(s, f);
    // Each shop: from and to along the wall, and its bays.
    let back = -RECESS;
    let set = -0.12;
    shopfront(
        s,
        f,
        [9.95, set],
        LEVELS,
        PAINTS,
        &[
            (Bay::Door, 1.45, set),
            (Bay::Blind, 0.4, set),
            (Bay::Glass, 1.7, back),
            (Bay::Pair, 1.8, back),
            (Bay::Tall, 0.25, set),
            (Bay::Glass, 0.8, set),
        ],
    );
    shopfront(
        s,
        f,
        [17.6, set],
        LEVELS,
        PAINTS,
        &[
            (Bay::Glass, 1.0, set),
            (Bay::Blind, 0.45, set),
            (Bay::Glass, 1.7, back),
            (Bay::Pair, 1.8, back),
            (Bay::Tall, 0.5, set),
            (Bay::Glass, 0.9, set),
        ],
    );
    shopfront(
        s,
        f,
        [25.3, set],
        LEVELS,
        PAINTS,
        &[
            (Bay::Door, 1.03, set),
            (Bay::Glass, 1.62, set),
            (Bay::Glass, 1.05, set),
            (Bay::Glass, 1.6, set),
            (Bay::Door, 1.0, set),
        ],
    );
    for u in [[11.75, 15.6], [19.0, 23.1]] {
        slab(s, PALE, f, u, [-1.945, -1.84], [-1.3, -0.03]);
    }
    for plan in DOORWAYS {
        let floor: Vec<_> = plan.iter().map(|&[u, v]| [u, STOOP, v]).collect();
        SITE.slope(s, [C(0x8f8c86); 2], &floor);
    }
    for u in LANTERNS {
        wall_lantern(s, f, u, -2.15);
    }
    s.signage(|s| sign(s, f));
}

fn tall(s: &mut Scene, f: Face) {
    let mut windows = Vec::new();
    for y in [[-0.42, 2.28], [3.5, 6.25]] {
        windows.extend([3.4, 5.65, 7.9].map(|u| Gap::new(u, 0.52, y, 0.2)));
    }
    let shop = Gap::new(5.35, 3.45, [-5.6, -1.92], 0.0);
    let all: Vec<_> = windows.iter().copied().chain([shop]).collect();
    brickwork(s, OLD_BRICK, f, [0.03, TALL], [FOOT, 8.35], 0.3, &all);
    for (i, w) in windows.iter().enumerate() {
        cased(
            s,
            f,
            w,
            [2, 1],
            if i == 1 {
                None
            } else {
                Some((BLIND, 0.45 + 0.1 * (i % 3) as f32))
            },
        );
        hood(s, PALE, f, w, 0.2, 0.42, 0.08);
        sill(s, PALE, f, w);
    }
    vents(s, [C(0x2d2a24), OLIVE], f, &[3.4, 5.65, 7.9], 7.65, [0.18, 0.18]);
    slab(s, DARK_BRICK, f, [0.4, TALL - 0.4], [7.3, 7.38], [0.0, 0.035]);
    panelled_cornice(s, f, [0.05, TALL], [8.35, 9.45], 3, [SAGE, CREAM, OLIVE, OLIVE]);
    slab(s, MAROON, f, [0.36, TALL - 0.31], [9.02, 9.15], [0.0, 0.2]);
    // A cream hood of metal over the shop front, and a maroon board under it.
    let (a, b) = (0.6, TALL - 0.35);
    slab(s, MAROON, f, [a, b], [-1.92, -1.66], [0.0, 0.1]);
    let hoods = [[0.0, -0.98], [0.32, -1.05], [0.5, -1.25], [0.55, -1.6], [0.0, -1.66]];
    for w in hoods.windows(2) {
        let p = |u: f32, i: usize| f.p(u, w[i][1], w[i][0]);
        sheet3(
            s,
            CREAM,
            &[p(a, 0), p(b, 0), p(b, 1), p(a, 1)],
            f.p((a + b) / 2.0, if w[1][1] < -1.62 { -20.0 } else { 1.0 }, 9.0),
        );
    }
    for (u, way) in [(a, -1.0), (b, 1.0)] {
        sheet3(s, CREAM, &hoods.map(|[d, y]| f.p(u, y, d)), f.p(u + way, -1.3, 0.2));
    }
    // Three tall bays, each a door between narrow lights, and paired posts.
    let set = -0.12;
    let bays = [(Bay::Tall, 0.4, set), (Bay::Door, 1.1, set), (Bay::Tall, 0.4, set)];
    for from in [1.95, 4.4, 6.85] {
        shopfront(s, f, [from, set], LEVELS, PAINTS, &bays);
    }
    for u in [3.98, 4.27, 6.43, 6.72] {
        pilaster(s, CREAM, f.moved(0.0, 0.0, -0.2), u, 0.09, [-5.42, -1.92], 0.24);
    }
}

fn sign(s: &mut Scene, f: Face) {
    slab(s, C(0x5c1f2c), f, [26.6, 30.1], [-1.62, -0.98], [0.28, 0.36]);
    slab(s, C(0xe6e6e2), f, [27.2, 29.5], [-1.58, -1.02], [0.3, 0.375]);
    let mid = f.moved(28.35, 0.0, 0.38);

    s.letters(
        Mat::Charcoal,
        "PEBBLE PATH",
        mid.p(0.0, -1.18, 0.0),
        f.right,
        f.out,
        0.032,
    );
    s.letters(Mat::Charcoal, "LAB", mid.p(0.0, -1.44, 0.0), f.right, f.out, 0.024);
    // A small microscope on the red end.
    let white = C(0xe6e6e2);
    slab(s, white, f, [29.65, 29.95], [-1.54, -1.5], [0.36, 0.375]);
    bar(s, white, f, [29.72, -1.12], [29.82, -1.38], 0.06, [0.36, 0.375]);
    slab(s, white, f, [29.68, 29.9], [-1.44, -1.4], [0.36, 0.38]);
}
