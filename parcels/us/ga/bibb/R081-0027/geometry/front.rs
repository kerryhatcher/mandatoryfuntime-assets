//! The Poplar Street front.

use super::*;

pub const PAINTS: Coat = Coat {
    post: CREAM,
    frame: CREAM,
    field: CREAM,
    line: BLACK,
    rim: CREAM,
    glass: GLASS,
};
const LEVELS: Levels = Levels {
    foot: -5.42,
    sill: -4.4,
    bar: -2.65,
    head: -1.95,
};

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let floors = |at: &[f32], half: f32, second: [f32; 2], third: [f32; 2]| -> Vec<Gap> {
        [second, third]
            .iter()
            .flat_map(|&y| at.iter().map(move |&u| Gap::new(u, half, y, 0.24)))
            .collect()
    };
    // The corner part.
    let shops: Vec<_> = [2.68, 6.76, 11.05]
        .iter()
        .map(|&u| Gap::new(u, 0.86, [-5.6, -1.93], 0.22))
        .collect();
    let narrow = Gap::new(14.35, 0.58, [-4.42, -2.12], 0.18);
    let door = Gap::new(15.9, 0.52, [-5.6, -2.33], 0.52);
    let others: Vec<_> = shops.iter().copied().chain([narrow, door]).collect();
    windowed(
        s,
        f,
        [0.0, A],
        [FOOT, 7.5],
        &floors(&[2.75, 6.78, 10.98, 14.2], 0.61, [-0.78, 2.05], [3.55, 6.2]),
        &others,
    );
    for o in &shops {
        shop_window(s, f, o, -4.62);
    }
    shop_window(s, f, &narrow, narrow.foot);
    sill(s, DARK_BRICK, f, &narrow);
    arched_door(s, f, &door);
    little_roof(s, f, &door);
    slab(s, DARK_BRICK, f, [0.0, A], [-1.22, -1.08], [0.0, 0.03]);
    cornice(
        s,
        f,
        [0.0, A],
        &Cornice {
            y: [7.5, 8.95],
            out: 0.62,
            board: CREAM,
            shelf: TEAL,
            brackets: None,
            teeth: None,
        },
    );
    slab(s, CREAM, f, [-0.02, A + 0.02], [8.52, 8.64], [0.0, 0.5]);
    for i in 0..21 {
        // Each bracket is a thin dark scroll.
        let u = 0.42 + 0.805 * i as f32;
        for (y, out) in [(8.4, 0.42), (8.22, 0.33), (8.03, 0.22), (7.85, 0.2), (7.68, 0.15)] {
            slab(s, BLACK, f, [u - 0.045, u + 0.045], [y - 0.07, y + 0.07], [0.0, out]);
        }
        slab(s, BLACK, f, [u - 0.025, u + 0.025], [7.55, 8.5], [0.0, 0.12]);
    }
    // The middle part.
    let side = Gap::new(17.8, 0.58, [-5.6, -1.9], 0.18);
    let shop = Gap::new(22.2, 3.2, [-5.6, -1.95], 0.0);
    windowed(
        s,
        f,
        [A, B],
        [FOOT, 9.3],
        &floors(&[17.65, 19.5, 22.0, 24.45], 0.55, [-0.68, 2.1], [3.4, 5.95]),
        &[side, shop],
    );
    arched_door(s, f, &side);
    corbels(s, f);
    let posts = [19.0, 21.02, 21.36, 22.98, 23.32, 25.4];
    for (kind, a, b) in [
        (Bay::Glass, posts[0], posts[1]),
        (Bay::Pair, posts[2], posts[3]),
        (Bay::Glass, posts[4], posts[5]),
    ] {
        bay(s, f, [[a, -0.12], [b, -0.12]], LEVELS, PAINTS, kind);
    }
    for u in [21.19, 23.15] {
        pilaster(s, TEAL, f.moved(0.0, 0.0, -0.17), u, 0.13, [-5.42, -1.95], 0.2);
    }
    // The west part.
    let shop = Gap::new(29.1, 2.95, [-5.6, -1.95], 0.0);
    windowed(
        s,
        f,
        [B, C_END],
        [FOOT, 8.05],
        &floors(&[26.95, 29.0, 31.0], 0.53, [-0.32, 2.35], [3.3, 5.92]),
        &[shop],
    );
    shopfront(
        s,
        f,
        [26.15, -0.12],
        LEVELS,
        PAINTS,
        &[
            (Bay::Glass, 1.4, -0.12),
            (Bay::Glass, 3.1, -0.12),
            (Bay::Pair, 1.4, -0.12),
        ],
    );
    vents(s, [BLACK, DARK_BRICK], f, &[26.95, 29.0, 31.0], 7.05, [0.17, 0.17]);
    slab(s, DARK_BRICK, f, [B + 0.3, C_END - 0.3], [6.72, 6.8], [0.0, 0.03]);
    panelled_cornice(s, f, [B, C_END], [8.05, 9.1], 3, [CREAM, CREAM, BLACK, CREAM]);
    // One teal board runs over both shop fronts, with the clinic's name.
    slab(s, TEAL, f, [18.8, C_END - 0.05], [-1.95, -1.42], [0.0, 0.12]);
    slab(s, CREAM, f, [18.75, C_END], [-1.42, -1.34], [0.0, 0.3]);
    slab(s, TEAL, f, [18.7, C_END], [-1.34, -1.12], [-0.02, 0.4]);
    let sign = f.moved(22.2, -1.55, 0.125);
    s.letters(
        Mat::Trim,
        "FIRST CHOICE PRIMARY CARE",
        sign.at,
        sign.right,
        sign.out,
        0.034,
    );
}

/// Glass with a bar across near its top, over a panel when `sill` is above its foot.
fn shop_window(s: &mut Scene, f: Face, o: &Gap, sill: f32) {
    let glass = Gap { foot: sill, ..*o };
    glazed(s, f, &glass, 0.14, Sash { panes: [1, 1], ..SASH });
    // It is one pane: the bar goes higher than a sash's would.
    let (a, b) = (o.u - o.half + 0.075, o.u + o.half - 0.075);
    let middle = (sill + o.top()) / 2.0;
    slab(s, GLASS, f, [a, b], [middle - 0.05, middle + 0.05], [-0.14, -0.065]);
    slab(s, CREAM, f, [a, b], [o.spring - 0.42, o.spring - 0.34], [-0.14, -0.06]);
    if sill > o.foot + 0.1 {
        let (a, b) = (o.u - o.half, o.u + o.half);
        slab(s, CREAM, f, [a, b], [o.foot, sill], [-0.14, -0.04]);
        slab(s, BLACK, f, [a + 0.14, b - 0.14], [-5.3, sill - 0.12], [-0.14, -0.026]);
        slab(s, CREAM, f, [a + 0.18, b - 0.18], [-5.26, sill - 0.16], [-0.14, -0.012]);
        slab(s, CREAM, f, [a, b], [sill - 0.05, sill + 0.02], [-0.14, 0.0]);
    }
}

/// A door with an arched light over it.
fn arched_door(s: &mut Scene, f: Face, o: &Gap) {
    let light = Gap { foot: -2.95, ..*o };
    let light = Gap {
        spring: light.spring.max(-2.9),
        ..light
    };
    glazed(s, f, &light, 0.14, Sash { panes: [1, 1], ..SASH });
    bay(
        s,
        f,
        [[o.u - o.half, -0.1], [o.u + o.half, -0.1]],
        Levels {
            head: -2.95,
            bar: -2.95,
            ..LEVELS
        },
        PAINTS,
        Bay::Door,
    );
}

/// The small gabled roof over the arched door, on two brackets.
fn little_roof(s: &mut Scene, f: Face, o: &Gap) {
    let (u, eave, peak) = (o.u, -2.35, -1.72);
    prism(
        s,
        DARK_BRICK,
        f,
        &[[u - 0.72, eave + 0.12], [u + 0.72, eave + 0.12], [u, peak - 0.02]],
        [0.0, 0.06],
    );
    band(
        s,
        CREAM,
        f,
        &arch(u, 0.52, o.spring, 0.52, 8),
        &arch(u, 0.62, o.spring, 0.62, 8),
        [0.02, 0.12],
    );
    for side in [-1.0, 1.0] {
        bar(s, CREAM, f, [u + side * 0.86, eave], [u, peak], 0.1, [0.0, 0.46]);
        bar(
            s,
            TEAL,
            f,
            [u + side * 0.93, eave + 0.03],
            [u, peak + 0.11],
            0.11,
            [0.0, 0.52],
        );
        let x = u + side * 0.76;
        slab(s, CREAM, f, [x - 0.08, x + 0.08], [-2.62, -2.33], [0.0, 0.4]);
        slab(s, CREAM, f, [x - 0.07, x + 0.07], [-2.95, -2.62], [0.0, 0.18]);
    }
}

/// The parapet of the middle part: a row of small brick arches under plain courses.
fn corbels(s: &mut Scene, f: Face) {
    slab(s, DARK_BRICK, f, [A, B], [8.15, 8.3], [0.0, 0.09]);
    for i in 0..13 {
        let u = A + 0.33 + (B - A - 0.66) * i as f32 / 12.0;
        slab(s, BRICK, f, [u - 0.14, u + 0.14], [7.62, 8.15], [0.0, 0.07]);
    }
    slab(s, DARK_BRICK, f, [A, B], [7.5, 7.62], [0.0, 0.05]);
    slab(s, DARK_BRICK, f, [A, B], [8.75, 8.85], [0.0, 0.06]);
    slab(s, DARK_BRICK, f, [A, B], [9.12, 9.35], [-0.32, 0.1]);
}
