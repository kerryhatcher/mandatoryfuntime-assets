//! The walls of white boards, their windows, the bay and the roofs.

use super::*;

/// The bay on the front of the western wing.
pub const BAY: [[f32; 2]; 4] = [[0.95, 0.0], [1.7, -1.05], [3.8, -1.05], [4.55, 0.0]];
pub const BAY_TOP: f32 = 28.75;

/// A window with two sashes under a small hood.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.13, u + half + 0.13],
        [low - 0.05, high + 0.16],
        [0.0, 0.04],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.2, u + half + 0.2],
        [high + 0.16, high + 0.26],
        [0.0, 0.15],
    );
    slab(
        s,
        SHADE,
        f,
        [u - half - 0.16, u + half + 0.16],
        [high + 0.12, high + 0.16],
        [0.0, 0.09],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.17, u + half + 0.17],
        [low - 0.12, low - 0.05],
        [0.0, 0.09],
    );
    slab(s, SHADE, f, [u - half, u + half], [low, high], [0.0, 0.048]);
    let middle = (low + high) / 2.0;
    for y in [[low + 0.05, middle - 0.025], [middle + 0.025, high - 0.05]] {
        slab(s, GLASS, f, [u - half + 0.05, u + half - 0.05], y, [0.0, 0.054]);
    }
}

/// One wall: the painted lower floor, a ledge, boards, and the frieze with its row of small blocks.
fn wall(s: &mut Scene, f: Face, u: [f32; 2], [low, high]: [f32; 2]) {
    slab(s, WHITE, f, u, [low, high], [-0.2, 0.0]);
    if low < FLOOR {
        slab(s, TRIM, f, u, [FLOOR - 0.2, FLOOR - 0.01], [0.0, 0.05]);
    }
    let from = low.max(FLOOR);
    let frieze = if high > LOW + 0.1 { high - 0.55 } else { high - 0.1 };
    let count = ((frieze - from) / 0.14) as usize;
    for i in 1..count {
        let y = from + 0.14 * i as f32;
        panel(s, LINE, f, u, [y - 0.01, y + 0.01], 0.004);
    }
    slab(s, TRIM, f, u, [frieze, high], [0.0, 0.03]);
    if high > LOW + 0.1 {
        let count = ((u[1] - u[0]) / 0.22) as usize;
        for i in 0..count {
            let x = u[0] + (u[1] - u[0]) * (i as f32 + 0.5) / count as f32;
            slab(
                s,
                SHADE,
                f,
                [x - 0.05, x + 0.05],
                [high - 0.16, high - 0.04],
                [0.03, 0.12],
            );
        }
    }
    for x in [u[0] + 0.08, u[1] - 0.08] {
        slab(s, TRIM, f, [x - 0.08, x + 0.08], [from, frieze], [0.0, 0.028]);
    }
}

pub fn draw(s: &mut Scene) {
    let full = [FOOT, EAVES];
    let site = &*SITE;
    let walls = [
        (site.facing(0.0), [0.0, 5.5], full),
        (site.right(5.5), [0.0, 2.5], full),
        (site.facing(2.5), [5.5, 13.0], full),
        (site.right(13.0), [2.5, 7.5], full),
        (site.right(16.5), [7.5, 13.6], full),
        (site.behind(13.6), [-16.5, -7.2], full),
        (site.left(7.2), [-13.6, -12.9], full),
        (site.left(7.2), [-12.9, -9.9], [LOW, EAVES]),
        (site.behind(9.9), [-7.2, 0.0], [LOW, EAVES]),
        (site.behind(12.9), [-7.2, 0.0], [FOOT, LOW]),
        (site.left(0.0), [-9.9, 0.0], [FLOOR - 0.2, EAVES]),
        (site.left(0.0), [-12.9, -9.9], [FOOT, LOW]),
    ];
    for (f, u, y) in walls {
        wall(s, f, u, y);
    }
    lower::outer(s);
    // The wall with the side door, in pieces round it.
    let f = site.facing(7.5);
    let [u, half, high] = room::DOOR;
    let span = [13.0, 16.5];
    slab(s, WHITE, f, span, [FOOT, FLOOR - 0.03], [-0.2, 0.0]);
    slab(
        s,
        WHITE,
        f,
        [u - half, u + half],
        [FLOOR + high, FLOOR + 3.2],
        [-0.2, 0.0],
    );
    for u in [[13.0, u - half], [u + half, 16.5]] {
        slab(s, WHITE, f, u, [FLOOR - 0.03, FLOOR + 3.2], [-0.2, 0.0]);
    }
    wall(s, f, span, [FLOOR + 3.2, EAVES]);
    let (down, up) = ([FLOOR + 0.6, FLOOR + 2.9], [29.45, 31.35]);
    // Upstairs, from the bay round the corner to the eastern side: pairs in both wings, single ones between.
    for u in [2.35, 3.15] {
        window(s, site.facing(0.0), u, 0.33, up);
    }
    for u in [6.8, 8.8, 11.6] {
        window(s, site.facing(2.5), u, 0.38, up);
    }
    for v in [3.8, 6.0] {
        window(s, site.right(13.0), v, 0.38, up);
    }
    for u in [14.35, 15.15] {
        window(s, site.facing(7.5), u, 0.33, up);
    }
    let low = [22.2, 23.6];
    {
        let v = room::EAST;
        window(s, site.right(16.5), v, 0.42, up);
        window(s, site.right(16.5), v, 0.42, down);
        window(s, site.right(16.5), v, 0.42, low);
    }
    // The western side: two windows over each other near the front and two farther in, a tall dark one between the floors, and a small one.
    let west = site.left(0.0);
    for v in [1.73, 4.93] {
        window(s, west, -v, 0.4, up);
        window(s, west, -v, 0.4, [25.45, 27.4]);
    }
    window(s, west, -8.36, 0.38, [27.55, 29.9]);
    for i in 0..18 {
        let y = 27.6 + 0.127 * i as f32;
        slab(s, C(0x3a3c42), west, [-8.71, -8.01], [y, y + 0.08], [0.05, 0.066]);
    }
    window(s, west, -7.3, 0.26, [25.25, 26.2]);
    window(s, west, -10.9, 0.32, [25.8, 26.65]);
    window(s, west, -10.1, 0.25, [22.9, 23.4]);
    window(s, west, -7.75, 0.22, [22.6, 23.35]);
    for v in lower::WINDOWS {
        window(s, west, -v, 0.42, [22.45, 23.95]);
    }
    for u in room::BACKS {
        for y in [up, down] {
            window(s, site.behind(13.6), -u, 0.42, y);
        }
    }
    window(s, site.behind(12.9), -3.4, 0.42, [FLOOR + 0.9, FLOOR + 2.6]);
    bay(s);
    roofs(s);
}

fn bay(s: &mut Scene) {
    let site = &*SITE;
    for (w, half) in BAY.windows(2).zip([0.3, 0.32, 0.3]) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let (f, _) = site.between(w[0], w[1]);
        let end = a.distance(b) / 2.0;
        let span = [-end, end];
        slab(s, BRICK, f, span, [FOOT, 24.1], [-0.1, 0.0]);
        slab(s, C(0x2c2a2b), f, [0.35 - end, end - 0.35], [22.3, 23.9], [0.0, 0.012]);
        slab(s, WHITE, f, span, [24.1, BAY_TOP - 0.1], [-0.1, 0.0]);
        for y in [[24.1, 24.3], [25.05, 25.15], [27.35, 27.5]] {
            slab(s, TRIM, f, span, y, [0.0, 0.05]);
        }
        slab(s, SHADE, f, [0.12 - end, end - 0.12], [24.45, 24.95], [0.0, 0.015]);
        slab(s, SHADE, f, [0.12 - end, end - 0.12], [27.65, 28.25], [0.0, 0.015]);
        // One window in each slanting side, two in front.
        let middles: &[f32] = if end > 0.9 { &[-0.47, 0.47] } else { &[0.0] };
        for &u in middles {
            slab(
                s,
                TRIM,
                f,
                [u - half - 0.08, u + half + 0.08],
                [25.15, 27.35],
                [0.0, 0.03],
            );
            slab(s, GLASS, f, [u - half, u + half], [25.22, 26.22], [0.0, 0.038]);
            slab(s, GLASS, f, [u - half, u + half], [26.27, 27.27], [0.0, 0.038]);
        }
        for u in [0.1 - end, end - 0.1] {
            slab(s, TRIM, f, [u - 0.06, u + 0.06], [27.9, 28.55], [0.0, 0.17]);
        }
        slab(
            s,
            TRIM,
            f,
            [-end - 0.08, end + 0.08],
            [28.5, BAY_TOP - 0.1],
            [0.0, 0.28],
        );
    }
    let out = [[0.6, 0.0], [1.5, -1.38], [4.0, -1.38], [4.9, 0.0]];
    let inner = [[1.2, 0.0], [1.85, -0.8], [3.65, -0.8], [4.3, 0.0]];
    for i in 0..3 {
        let at = |p: [f32; 2], y: f32| [p[0], y, p[1]];
        site.slope(
            s,
            [ROOF, TRIM],
            &[
                at(out[i], BAY_TOP - 0.08),
                at(out[i + 1], BAY_TOP - 0.08),
                at(inner[i + 1], 29.05),
                at(inner[i], 29.05),
            ],
        );
    }
    site.level(s, ROOF, &inner, 29.05, true);
}

fn roofs(s: &mut Scene) {
    let site = &*SITE;
    // The eaves reach out over the walls; the steep sides end at a flat top.
    for (eaves, top) in [
        ([-0.6, -0.6, 6.1, 10.5], [1.55, 1.55, 3.95, 8.35]),
        ([2.0, 1.9, 13.6, 10.5], [3.95, 4.05, 11.45, 8.35]),
        ([6.6, 6.9, 17.1, 14.2], [8.75, 9.05, 14.95, 12.05]),
    ] {
        let [a, b, c, d] = eaves;
        site.cuboid(s, TRIM, [a, c], [EAVES - 0.02, EAVES + 0.2], [b, d]);
        site.cuboid(
            s,
            SHADE,
            [a + 0.12, c - 0.12],
            [EAVES - 0.12, EAVES - 0.02],
            [b + 0.12, d - 0.12],
        );
        site.hip(
            s,
            ROOF,
            [a - 0.03, b - 0.03, c + 0.03, d + 0.03],
            top,
            [EAVES + 0.21, TOP],
        );
    }
    site.slope(
        s,
        [ROOF, TRIM],
        &[
            [-0.25, LOW + 0.02, 13.2],
            [7.2, LOW + 0.02, 13.2],
            [7.2, LOW + 0.3, 9.9],
            [-0.25, LOW + 0.3, 9.9],
        ],
    );
    // The brick chimneys, from the aerial photo; the one in the west has clay pots.
    site.chimney(s, BRICK, [1.0, 7.7], [0.35, 0.55], [33.0, 36.2]);
    site.chimney(s, BRICK, [11.6, 13.3], [0.55, 0.3], [32.6, 35.3]);
    site.chimney(s, BRICK, [8.0, 8.9], [0.6, 0.4], [34.0, 36.7]);
    for v in [7.35, 7.7, 8.05] {
        let p = site.at(1.0, v);
        lathe(
            s,
            C(0xe3d8c4),
            [p.x, p.y],
            &[(36.2, 0.14), (36.8, 0.12), (36.82, 0.15), (36.9, 0.15)],
            10,
            0.0,
        );
    }
}
