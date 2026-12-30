//! The front on the boulevard.

use super::*;

const SHOP: Coat = Coat {
    post: NAVY,
    frame: NAVY,
    field: NAVY,
    line: C(0x272a47),
    rim: NAVY,
    glass: C(0x46545c),
};
const STEEL: Coat = Coat {
    post: C(0x9da3a6),
    frame: C(0x9da3a6),
    field: C(0x46545c),
    line: C(0x46545c),
    rim: C(0x9da3a6),
    glass: C(0x2b333b),
};
const PAPER: Ink = C(0xb9bdba);
const Y: Levels = Levels {
    foot: -5.42,
    sill: -4.75,
    bar: -2.85,
    head: -2.1,
};
const SET: f32 = -0.14;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    // The first six windows and four shops are in the photo; the rest go on in the same way.
    let sashes = |at: &[f32]| -> Vec<Gap> { at.iter().map(|&u| Gap::new(u, 0.57, [0.24, 2.6], 0.0)).collect() };
    let shop = |a: f32, b: f32, top: f32| Gap::new((a + b) / 2.0, (b - a) / 2.0, [FOOT + 0.02, top], 0.0);
    storeys(
        s,
        f,
        [0.0, TALL],
        3.95,
        &sashes(&[1.73, 5.98, 9.24, 12.72, 16.58, 20.65, 24.6, 28.5, 32.4]),
        &[
            shop(1.3, 5.6, -2.1),
            shop(6.5, 10.9, -2.1),
            shop(11.95, 16.5, -2.2),
            shop(17.6, 23.2, -2.35),
            shop(24.8, 29.3, -2.2),
            shop(30.4, 34.9, -2.2),
        ],
    );
    storeys(
        s,
        f,
        [TALL, END],
        3.75,
        &sashes(&[38.4, 42.2, 46.0, 49.8, 53.6, 57.4, 61.4]),
        &[
            shop(37.6, 42.4, -2.2),
            shop(44.4, 49.2, -2.2),
            shop(51.2, 56.0, -2.2),
            shop(58.0, 62.8, -2.2),
        ],
    );
    for (u, top) in [([0.0, TALL], 3.95), ([TALL, END], 3.75)] {
        slab(s, BRICK, f, u, [top, top + 0.14], [-0.3, 0.06]);
        slab(s, BRICK, f, u, [top + 0.14, top + 0.28], [-0.3, 0.13]);
        slab(s, DARK_BRICK, f, u, [top + 0.28, top + 0.42], [-0.34, 0.2]);
    }
    // Two of the old openings kept the scar of a higher head.
    for u in [12.72, 16.58] {
        for side in [-1.0, 1.0] {
            bar(s, C(0xb9a08e), f, [u + side * 0.62, 2.95], [u, 3.6], 0.05, [0.0, 0.012]);
        }
    }
    // The yellow brick of the corner, in blocks.
    for i in 0..8 {
        let y = -0.48 + 0.55 * i as f32;
        let wide = if i % 2 == 0 { 1.0 } else { 0.6 };
        slab(s, TAN, f, [-0.02, wide], [y, y + 0.55], [0.0, 0.02]);
        slab(s, TAN, SITE.left(0.0), [-1.6 + wide, 0.0], [y, y + 0.55], [0.0, 0.02]);
    }
    for u in [3.45, 10.2, 15.1, 22.5, 32.0, 35.0] {
        let wide = if u < 4.0 { 0.62 } else { 0.42 };
        SITE.cuboid(s, BRICK, [u - wide, u + wide], [4.0, 5.15], [0.02, 0.7]);
        SITE.cuboid(
            s,
            DARK_BRICK,
            [u - wide - 0.07, u + wide + 0.07],
            [5.15, 5.4],
            [-0.05, 0.77],
        );
        SITE.cuboid(s, BRICK, [u - wide, u + wide], [5.4, 5.5], [0.02, 0.7]);
    }
    bar_front(s, f);
    others(s, f);
    for (u, high) in [(1.73, 0.27), (16.58, 0.27)] {
        cooler(s, f, u, high);
    }
    TABLES
        .iter()
        .zip([C(0x3c3350), C(0x5d6b78)])
        .for_each(|(at, paint)| table(s, *at, paint));
}

/// An air conditioner in the foot of a window.
fn cooler(s: &mut Scene, f: Face, u: f32, y: f32) {
    slab(s, WHITE, f, [u - 0.33, u + 0.33], [y + 0.05, y + 0.45], [-0.1, 0.3]);
    slab(s, C(0x7d8284), f, [u - 0.27, u + 0.27], [y + 0.1, y + 0.4], [0.3, 0.31]);
}

/// The bar: two fronts of dark blue wood, with glass blocks under their windows.
fn bar_front(s: &mut Scene, f: Face) {
    shopfront(
        s,
        f,
        [1.3, SET],
        Y,
        SHOP,
        &[(Bay::Door, 1.33, SET), (Bay::Glass, 1.48, SET), (Bay::Glass, 1.49, SET)],
    );
    shopfront(
        s,
        f,
        [6.5, SET],
        Y,
        SHOP,
        &[(Bay::Glass, 1.3, SET), (Bay::Pair, 1.65, SET), (Bay::Blind, 1.45, SET)],
    );
    for [a, b] in [[2.7, 4.04], [4.18, 5.53], [6.57, 7.73], [9.52, 10.83]] {
        slab(s, C(0xc6cbbd), f, [a, b], [-5.4, -4.8], [SET, SET + 0.075]);
        let across = ((b - a) / 0.2).round();
        for i in 1..across as usize {
            let u = a + (b - a) * i as f32 / across;
            slab(
                s,
                C(0x8f9688),
                f,
                [u - 0.01, u + 0.01],
                [-5.4, -4.8],
                [SET, SET + 0.085],
            );
        }
        for y in [-5.2, -5.0] {
            slab(s, C(0x8f9688), f, [a, b], [y - 0.01, y + 0.01], [SET, SET + 0.085]);
        }
    }
    slab(s, NAVY, f, [9.55, 10.8], [-4.7, -2.95], [SET, SET + 0.07]);
    slab(s, C(0x22243a), f, [9.8, 10.5], [-3.95, -3.35], [SET, SET + 0.08]);

    s.letters(
        Mat::Trim,
        "VELVET KITE",
        f.p(10.15, -3.62, SET + 0.085),
        f.right,
        f.out,
        0.0095,
    );
    s.letters(Mat::Trim, "CAFE", f.p(10.15, -3.83, SET + 0.085), f.right, f.out, 0.014);
    // A shelf to stand at, along the first window.
    slab(s, C(0x9a6b3a), f, [2.7, 5.55], [-3.95, -3.88], [SET + 0.06, 0.32]);
}

/// The next shops. The first has a bare awning frame, and the second is the barber's.
fn others(s: &mut Scene, f: Face) {
    let light = Coat {
        post: NAVY,
        frame: GREY,
        field: GREY,
        line: GREY,
        rim: NAVY,
        glass: PAPER,
    };
    let y = Levels { head: -2.2, ..Y };
    shopfront(s, f, [11.95, SET], y, light, &[(Bay::Glass, 1.4, SET)]);
    shopfront(
        s,
        f,
        [13.35, SET],
        Levels { bar: -3.2, ..y },
        STEEL,
        &[(Bay::Pair, 1.45, SET)],
    );
    shopfront(s, f, [14.8, SET], y, light, &[(Bay::Glass, 1.7, SET)]);
    for u in [12.65, 15.65] {
        slab(s, WHITE, f, [u - 0.4, u + 0.4], [-2.82, -2.38], [-0.1, 0.35]);
        slab(s, C(0x7d8284), f, [u - 0.34, u + 0.34], [-2.77, -2.43], [0.35, 0.36]);
    }
    let pipe = C(0xa7abad);
    for u in [11.8, 13.4, 15.0, 16.7] {
        bar(
            s,
            pipe,
            Face::new(f.p(u, 0.0, 0.0), f.right),
            [-0.02, -2.0],
            [-0.95, -2.95],
            0.03,
            [-0.015, 0.015],
        );
        slab(s, pipe, f, [u - 0.015, u + 0.015], [-2.97, -2.94], [0.0, 0.95]);
    }
    for (y, d) in [(-2.0, 0.02), (-2.95, 0.94)] {
        slab(s, pipe, f, [11.8, 16.7], [y - 0.015, y + 0.015], [d, d + 0.03]);
    }
    // The barber's shop, behind dark red glass.
    let red = Coat {
        post: GREY,
        frame: GREY,
        field: GREY,
        line: GREY,
        rim: GREY,
        glass: C(0x4b1c26),
    };
    let y = Levels {
        sill: -4.85,
        bar: -2.35,
        head: -2.35,
        ..Y
    };
    shopfront(s, f, [17.6, SET], y, red, &[(Bay::Glass, 2.0, SET)]);
    shopfront(
        s,
        f,
        [19.6, SET],
        Levels { bar: -3.2, ..y },
        STEEL,
        &[(Bay::Door, 1.1, SET)],
    );
    shopfront(s, f, [20.7, SET], y, red, &[(Bay::Glass, 2.5, SET)]);

    s.letters(
        Mat::Trim,
        "SIDEWALK",
        f.p(18.6, -3.65, SET + 0.03),
        f.right,
        f.out,
        0.03,
    );
    s.letters(Mat::Trim, "SNIPS", f.p(18.6, -3.95, SET + 0.03), f.right, f.out, 0.02);
    for [u, y] in [
        [21.3, -3.6],
        [21.7, -3.3],
        [21.9, -3.8],
        [22.3, -3.45],
        [22.4, -3.95],
        [21.5, -4.1],
    ] {
        disc(s, WHITE, f, [u, y], 0.13, SET + 0.03);
    }
    for (a, wide) in [
        (24.8, 4.5),
        (30.4, 4.5),
        (37.6, 4.8),
        (44.4, 4.8),
        (51.2, 4.8),
        (58.0, 4.8),
    ] {
        let y = Levels { head: -2.2, ..Y };
        shopfront(
            s,
            f,
            [a, SET],
            y,
            light,
            &[
                (Bay::Glass, (wide - 1.2) / 2.0, SET),
                (Bay::Door, 1.2, SET),
                (Bay::Glass, (wide - 1.2) / 2.0, SET),
            ],
        );
    }
}

/// A picnic table, along the pavement.
fn table(s: &mut Scene, [u, v]: [f32; 2], paint: Ink) {
    let ground = map::ground(SITE.at(u, v));
    let mut plank = |u: [f32; 2], y: [f32; 2], v: [f32; 2]| SITE.cuboid(s, paint, u, [ground + y[0], ground + y[1]], v);
    for i in 0..4 {
        let from = v - 0.37 + 0.19 * i as f32;
        plank([u - 0.95, u + 0.95], [0.7, 0.75], [from, from + 0.17]);
    }
    for side in [-1.0, 1.0] {
        let w = v + side * 0.6;
        plank([u - 0.95, u + 0.95], [0.4, 0.45], [w - 0.14, w + 0.14]);
        for x in [u - 0.65, u + 0.65] {
            plank(
                [x - 0.04, x + 0.04],
                [0.0, 0.7],
                [v + side * 0.25 - 0.05, v + side * 0.25 + 0.05],
            );
            plank([x - 0.04, x + 0.04], [0.0, 0.4], [w - 0.05, w + 0.05]);
        }
    }
    for x in [u - 0.65, u + 0.65] {
        plank([x - 0.035, x + 0.035], [0.32, 0.4], [v - 0.7, v + 0.7]);
    }
}
