//! The fronts on Poplar Street and Third Street.

use super::*;

const COAT: Coat = Coat {
    post: CREAM,
    frame: OLIVE,
    field: CREAM,
    line: MAROON,
    rim: MAROON,
    glass: C(0x4f5d5f),
};
const HEAD: f32 = -0.55;
/// How far the glass is set in, and the doors.
const SET: f32 = -0.12;
const BACK: f32 = -1.4;

/// The heights of the shop fronts of one of the buildings.
fn levels(i: usize) -> Levels {
    Levels {
        foot: GROUND[i] - 0.06,
        sill: GROUND[i] + 0.9,
        bar: HEAD - 0.85,
        head: HEAD,
    }
}

/// The middle of the brick between the two shops of a building, where the stair to the flats goes up.
pub fn stair(i: usize) -> f32 {
    (ENDS[i] + ENDS[i + 1]) / 2.0
}

/// The two shops of a building, from and to.
fn shops(i: usize) -> [[f32; 2]; 2] {
    let (a, b, m) = (ENDS[i], ENDS[i + 1], stair(i));
    [[a + 0.4, m - 1.3], [m + 1.3, if i == 3 { b - 0.9 } else { b - 0.4 }]]
}

/// Every shop, and from where to where its doorway goes at the street.
fn ways() -> impl Iterator<Item = ([f32; 2], [f32; 2])> {
    // The corner shop's doorway is wider, and hard by its first post.
    (0..4)
        .flat_map(shops)
        .enumerate()
        .map(|(i, [a, b])| ([a, b], [if i == 7 { a + 0.45 } else { a + 1.5 }, b - 1.5]))
}

/// The floors of the doorways, with their heights.
pub fn doorways() -> impl Iterator<Item = (Vec<[f32; 2]>, f32)> {
    ways().enumerate().map(|(i, (_, [a, b]))| {
        (
            vec![
                [a, -0.02],
                [b, -0.02],
                [b - if i == 7 { 1.05 } else { 0.6 }, DEEP - 0.05],
                [a + 0.6, DEEP - 0.05],
            ],
            GROUND[i / 2] - 0.04,
        )
    })
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for i in 0..4 {
        building(s, f, i);
    }
    for (plan, y) in doorways() {
        let floor: Vec<_> = plan.iter().map(|&[u, v]| [u, y, v]).collect();
        SITE.slope(s, [C(0x8f8c86); 2], &floor);
    }
    // A pier stands between each two buildings, and at both ends.
    for (i, u) in ENDS.into_iter().enumerate() {
        let u = u.clamp(0.28, END - 0.28);
        let low = if i == 4 { 0.2 } else { FOOT };
        slab(s, BRICK, f, [u - 0.28, u + 0.28], [low, 8.35], [-0.5, 0.12]);
        slab(s, DARK_BRICK, f, [u - 0.36, u + 0.36], [8.35, 8.5], [-0.58, 0.2]);
        slab(s, DARK_BRICK, f, [u - 0.32, u + 0.32], [7.9, 8.0], [-0.54, 0.16]);
    }
    third(s);
}

fn building(s: &mut Scene, f: Face, i: usize) {
    let (a, b, m) = (ENDS[i], ENDS[i + 1], stair(i));
    let step = (b - a) / 7.55;
    let arched = i == 0 || i == 3;
    let windows: Vec<Gap> = [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0]
        .iter()
        .map(|&n| Gap::new(m + n * step, 0.5, [0.72, 3.25], if arched { 0.26 } else { 0.0 }))
        .collect();
    let door = Gap::new(m, 0.55, [FOOT + 0.02, -0.95], 0.55);
    let blind = Gap::new(m, 0.55, [0.72, 3.75], 0.55);
    let fronts = shops(i);
    let all: Vec<Gap> = windows
        .iter()
        .copied()
        .chain([door])
        .chain(fronts.map(|[a, b]| Gap::new((a + b) / 2.0, (b - a) / 2.0, [FOOT + 0.02, HEAD], 0.0)))
        .collect();
    let end = if i == 3 { b - 0.02 } else { b };
    brickwork(s, BRICK, f, [a, end], [FOOT, 7.9], 0.3, &all);
    for (j, w) in windows.iter().enumerate() {
        cased(
            s,
            f,
            w,
            [Some((BLIND, 1.0)), None, Some((BLIND, 0.5)), Some((BLIND, 1.0))][(j * 5 + i) % 4],
        );
        if arched {
            hood(s, DARK_BRICK, f, w, 0.3, 0.0, 0.04);
            hood(s, BRICK, f, w, 0.19, 0.0, 0.055);
        } else {
            peaked(s, f, w);
        }
        for side in [-0.5, 0.5] {
            if j != 2 || side < 0.0 {
                disc(s, C(0x3a2420), f, [w.u + side * step, 4.55], 0.1, 0.02);
            }
        }
    }
    // Over the stair is a blind arch as tall as a window.
    hood(s, DARK_BRICK, f, &blind, 0.3, 0.0, 0.05);
    hood(s, BRICK, f, &blind, 0.18, 2.4, 0.065);
    sill(s, STONE, f, &blind);
    arcades(s, f, [a + 0.28, b - 0.28], if arched { 0.52 } else { 0.4 });
    // The door to the stair, with its lanterns.
    let y = levels(i);
    let light = Gap {
        foot: -2.05,
        spring: door.spring,
        ..door
    };
    glazed(
        s,
        f,
        &light,
        0.14,
        Sash {
            frame: CREAM,
            glass: GLASS,
            panes: [1, 1],
            blind: None,
        },
    );
    bay(
        s,
        f,
        [[m - 0.55, SET], [m + 0.55, SET]],
        Levels {
            bar: -2.05,
            head: -2.05,
            ..y
        },
        Coat { glass: OLIVE, ..COAT },
        Bay::Door,
    );
    hood(s, DARK_BRICK, f, &door, 0.24, 0.0, 0.03);
    for side in [-0.98, 0.98] {
        wall_lantern(s, f, m + side, -1.35);
    }
    for (j, [a, b]) in fronts.into_iter().enumerate() {
        if i == 3 && j == 1 {
            corner(s, f, [a, b], y);
            continue;
        }
        let way = [
            (Bay::Glass, 1.5, SET),
            (Bay::Glass, 0.6, BACK),
            (Bay::Pair, b - a - 4.2, BACK),
            (Bay::Glass, 0.6, SET),
            (Bay::Glass, 1.5, SET),
        ];
        shopfront(s, f, [a, SET], y, COAT, &way);
        slab(s, MAROON, f, [a + 1.45, b - 1.45], [HEAD - 0.06, HEAD], [-1.5, -0.03]);
        shelf(s, f, [a - 0.25, b + 0.25]);
    }
}

/// The shop on the corner of Third Street stands on cream pillars, with a wide doorway.
fn corner(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: Levels) {
    let set = -0.12;
    shopfront(
        s,
        f,
        [a + 0.45, set],
        y,
        COAT,
        &[
            (Bay::Glass, 0.6, BACK),
            (Bay::Glass, 1.5, BACK),
            (Bay::Door, 1.2, BACK),
            (Bay::Glass, b - a - 5.25, set),
            (Bay::Glass, 1.5, set),
        ],
    );
    slab(s, MAROON, f, [a + 0.4, b - 1.45], [HEAD - 0.06, HEAD], [-1.5, -0.03]);
    pillar(s, f, [a, a + 0.45], y.foot);
    pillar(s, f, [b, END + 0.06], y.foot);
    shelf(s, f, [a - 0.15, END + 0.06]);
}

fn pillar(s: &mut Scene, f: Face, u: [f32; 2], foot: f32) {
    slab(s, CREAM, f, u, [foot, HEAD], [-0.3, 0.1]);
    slab(
        s,
        CREAM,
        f,
        [u[0] - 0.05, u[1] + 0.05],
        [foot, foot + 0.75],
        [-0.3, 0.16],
    );
    slab(
        s,
        MAROON,
        f,
        [u[0] - 0.02, u[1] + 0.02],
        [foot + 0.75, foot + 0.82],
        [-0.3, 0.13],
    );
}

/// The boards and the moulding over a shop front.
fn shelf(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, MAROON, f, u, [HEAD + 0.012, HEAD + 0.1], [0.0, 0.14]);
    slab(s, CREAM, f, u, [HEAD + 0.1, HEAD + 0.42], [0.0, 0.17]);
    slab(s, MAROON, f, u, [HEAD + 0.42, HEAD + 0.47], [0.0, 0.2]);
    slab(
        s,
        OLIVE,
        f,
        [u[0] - 0.05, u[1] + 0.05],
        [HEAD + 0.47, HEAD + 0.6],
        [0.0, 0.28],
    );
    slab(
        s,
        OLIVE,
        f,
        [u[0] - 0.1, u[1] + 0.1],
        [HEAD + 0.6, HEAD + 0.7],
        [0.0, 0.4],
    );
}

/// A flat brick arch with a small peak of brick over it.
fn peaked(s: &mut Scene, f: Face, w: &Gap) {
    let y = w.top();
    slab(s, DARK_BRICK, f, [w.u - 0.68, w.u + 0.68], [y, y + 0.2], [0.0, 0.05]);
    for side in [-1.0, 1.0] {
        slab(
            s,
            DARK_BRICK,
            f,
            [w.u + side * 0.64 - 0.09, w.u + side * 0.64 + 0.09],
            [y - 0.3, y],
            [0.0, 0.05],
        );
        bar(
            s,
            DARK_BRICK,
            f,
            [w.u + side * 0.56, y + 0.23],
            [w.u, y + 0.56],
            0.09,
            [0.0, 0.07],
        );
    }
}

/// Two rows of small brick arches under the top of the wall.
fn arcades(s: &mut Scene, f: Face, [a, b]: [f32; 2], every: f32) {
    let count = ((b - a) / every).round() as usize;
    let step = (b - a) / count as f32;
    for i in 0..count {
        let u = a + step * (i as f32 + 0.5);
        let half = step * 0.3;
        // The lower row: arches that stand on nothing.
        band(
            s,
            BRICK,
            f,
            &arch(u, half, 5.62, half, 5),
            &arch(u, step * 0.5, 5.62, step * 0.5, 5),
            [0.0, 0.07],
        );
        slab(s, BRICK, f, [u + half, u + step - half], [5.3, 5.62], [0.0, 0.07]);
        slab(s, C(0x4a2822), f, [u - half, u + half], [5.3, 5.62], [0.0, 0.012]);
        for k in [-0.25, 0.25] {
            slab(
                s,
                BRICK,
                f,
                [u + k * step - 0.06, u + k * step + 0.06],
                [6.62, 7.2],
                [0.0, 0.08],
            );
        }
    }
    slab(s, DARK_BRICK, f, [a, b], [6.0, 6.1], [0.0, 0.09]);
    slab(s, DARK_BRICK, f, [a, b], [5.02, 5.1], [0.0, 0.04]);
    slab(s, DARK_BRICK, f, [a, b], [6.42, 6.5], [0.0, 0.05]);
    slab(s, BRICK, f, [a, b], [7.2, 7.34], [0.0, 0.11]);
    slab(s, C(0x2c3b38), f, [a, b], [7.9, 7.97], [-0.36, 0.1]);
}

/// The side on Third Street: one bay of the corner shop, and plain brick over and beside it.
fn third(s: &mut Scene) {
    let f = SITE.right(END);
    let shop = Gap::new(2.45, 1.45, [FOOT + 0.02, HEAD], 0.0);
    let windows: Vec<Gap> = [10.5, 14.0, 17.5, 22.5]
        .iter()
        .map(|&u| Gap::new(u, 0.5, [0.72, 3.0], 0.26))
        .collect();
    let all: Vec<Gap> = windows.iter().copied().chain([shop]).collect();
    brickwork(s, BRICK, f, [0.02, FAR], [FOOT, 4.9], 0.3, &all);
    for w in &windows {
        cased(s, f, w, Some((BLIND, 1.0)));
        hood(s, DARK_BRICK, f, w, 0.26, 0.0, 0.03);
    }
    for i in 0..6 {
        // The top falls to the back in steps.
        let (from, to, top) = (
            0.4 + 3.36 * i as f32,
            0.4 + 3.36 * (i + 1) as f32,
            7.9 - 0.42 * i as f32,
        );
        slab(s, BRICK, f, [from, to], [4.9, top], [-0.3, 0.0]);
        slab(s, DARK_BRICK, f, [from, to], [top, top + 0.08], [-0.34, 0.05]);
    }
    let y = levels(3);
    shopfront(s, f, [1.0, SET], y, COAT, &[(Bay::Glass, 2.9, SET)]);
    pillar(s, f, [-0.04, 0.95], y.foot);
    pillar(s, f, [3.98, 4.7], y.foot);
    shelf(s, f, [-0.06, 4.8]);
    slab(s, C(0x8b8a85), f, [2.7, 3.05], [5.5, 5.7], [0.0, 0.3]);
}
